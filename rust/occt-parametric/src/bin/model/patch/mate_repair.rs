//! Reviewable planar face choices for a failed STEP-backed mate endpoint.
use super::*;
use occt_bridge::{Shape, ShapeType, Vec3};

const MAX_TARGETS: usize = 4;
const MAX_CANDIDATES: usize = 8;
const FACE_SCAN_LIMIT: usize = 2048;
const SELECTOR_TOLERANCE_MM: f64 = 0.01;

pub(super) struct Guidance<'model, 'session> {
    original: &'model ModelDocument,
    accepted: Option<InstanceGraph<'model>>,
    accepted_datums: AssemblyDatums<'session>,
    session: &'session Session,
    remaining: usize,
}

impl<'model, 'session> Guidance<'model, 'session> {
    pub(super) fn new(
        original: &'model ModelDocument,
        graph: &InstanceGraph<'_>,
        session: &'session Session,
    ) -> Self {
        let mut accepted = original.instance_graph().ok();
        if let Some(accepted) = &mut accepted {
            // For a newly introduced configuration, compare with the accepted base.
            let _ = accepted.set_active_configuration(graph.active_configuration());
        }
        Self {
            original,
            accepted,
            accepted_datums: AssemblyDatums::new(session),
            session,
            remaining: MAX_TARGETS,
        }
    }

    pub(super) fn for_mate(
        &mut self,
        graph: &InstanceGraph<'_>,
        mate: &AssemblyRelationship,
        datums: &mut AssemblyDatums<'_>,
    ) -> Vec<Value> {
        let mut repairs = Vec::new();
        for endpoint in [&mate.first, &mate.second] {
            if self.remaining == 0 {
                break;
            }
            let Err(error) = datums.local(graph, endpoint) else {
                continue;
            };
            let status = match error.selection_issue {
                Some(SelectionIssue::Missing) => "missing",
                Some(SelectionIssue::Ambiguous) => "ambiguous",
                None => continue,
            };
            if let Some(repair) = self.for_endpoint(graph, endpoint, status) {
                self.remaining -= 1;
                repairs.push(repair);
            }
        }
        repairs
    }

    fn for_endpoint(
        &mut self,
        graph: &InstanceGraph<'_>,
        endpoint: &DatumRef,
        status: &str,
    ) -> Option<Value> {
        let part = graph.resolve(&endpoint.instance).ok()?;
        let datum = datum_chain(&datum_index(&part.definition.datums), &endpoint.datum)
            .into_iter()
            .last()?;
        let DatumKind::FacePlane {
            input,
            face,
            distance,
        } = &datum.kind
        else {
            return None;
        };
        if !part.definition.features.iter().any(|feature| {
            feature.id == *input && matches!(feature.operation, FeatureOperation::StepSolid(_))
        }) {
            return None;
        }
        let original_datum = std::iter::once(&self.original.family)
            .chain(&self.original.additional_families)
            .find(|family| family.id == part.definition.id)
            .and_then(|family| family.datums.iter().find(|prior| prior.id == datum.id));
        let accepted_plane = self.accepted.as_ref().and_then(|accepted| {
            self.accepted_datums
                .local(accepted, &DatumRef::new(&endpoint.instance, &datum.id))
                .ok()
        });
        let mut row = json!({"instance": endpoint.instance, "mate_datum": endpoint.datum,
            "family": part.definition.id, "datum": datum.id, "output": input, "status": status,
            "coordinate_system": "family-local", "candidates": []});
        let result = (|| {
            let (generated, _) = partial_geometry(&part, self.session)?;
            let shape = generated.shape(input).ok_or_else(|| {
                ModelError::new(format!("STEP output '{input}' was not generated"))
            })?;
            let total = self.session.subshape_count(shape, ShapeType::Face)?;
            if total > FACE_SCAN_LIMIT {
                return Err(ModelError::new(format!(
                    "STEP output has {total} faces; automatic repair scans up to {FACE_SCAN_LIMIT}"
                )));
            }
            let matches = part
                .select_faces(self.session, &generated, input, face)
                .ok();
            let (source, faces) = match matches {
                Some(matches) if !matches.is_empty() => ("selector_matches", matches),
                _ => (
                    "step_output",
                    self.session.subshapes(shape, ShapeType::Face)?,
                ),
            };
            let mut planar = Vec::new();
            for shape in faces {
                if self.session.face_is_planar(&shape)? {
                    planar.push(Candidate {
                        center: self.session.center_of_mass(&shape)?,
                        normal: self.session.face_normal(&shape)?,
                        area: self.session.surface_area(&shape)?,
                        shape,
                    });
                }
            }
            planar.sort_by(|left, right| left.cmp(right, accepted_plane));
            let candidates: Result<Vec<_>, ModelError> = planar.iter().take(MAX_CANDIDATES).map(|candidate| {
                let center = candidate.center;
                let selector = FaceSelector::NearestCenter {
                    target: VectorExpr::Literal(VectorQuantity::lengths(center.x, center.y, center.z, LengthUnit::Millimeter)),
                    maximum_distance: ScalarExpr::Literal(Quantity::length(SELECTOR_TOLERANCE_MM, LengthUnit::Millimeter)),
                };
                let mut choice = json!({"center_mm": coordinates(center), "normal": coordinates(candidate.normal), "area_mm2": candidate.area});
                let selected = part.select_faces(self.session, &generated, input, &selector);
                if let Ok(selected) = selected && let [face] = selected.as_slice()
                    && self.session.is_same(face, &candidate.shape)? {
                    let replacement = DatumDefinition {id: datum.id.clone(), kind: DatumKind::FacePlane {
                        input: input.clone(), face: Box::new(selector), distance: distance.clone(),
                    }};
                    choice["change"] = match original_datum {
                        Some(expected) => json!({"action": "replace_datum", "family": part.definition.id, "expected": expected, "datum": replacement}),
                        None => json!({"action": "add_datum", "family": part.definition.id, "datum": replacement}),
                    };
                } else {
                    choice["message"] = json!("a centroid selector does not uniquely identify this face");
                }
                Ok(choice)
            }).collect();
            row["source"] = json!(source);
            row["candidate_count"] = json!(planar.len());
            row["candidates"] = json!(candidates?);
            Ok::<_, ModelError>(())
        })();
        if let Err(error) = result {
            row["message"] = json!(error.message);
        }
        Some(row)
    }
}

struct Candidate<'session> {
    center: Vec3,
    normal: Vec3,
    area: f64,
    shape: Shape<'session>,
}

impl Candidate<'_> {
    fn cmp(&self, other: &Self, accepted: Option<ResolvedDatum>) -> std::cmp::Ordering {
        let alignment = |candidate: &Self, normal: Vec3| {
            candidate.normal.x * normal.x
                + candidate.normal.y * normal.y
                + candidate.normal.z * normal.z
        };
        let distance = |candidate: &Self, origin: Vec3| {
            (candidate.center.x - origin.x)
                .hypot(candidate.center.y - origin.y)
                .hypot(candidate.center.z - origin.z)
        };
        let ordering = match accepted {
            Some(ResolvedDatum::Plane { origin, normal }) => alignment(other, normal)
                .total_cmp(&alignment(self, normal))
                .then_with(|| distance(self, origin).total_cmp(&distance(other, origin))),
            _ => std::cmp::Ordering::Equal,
        };
        ordering
            .then_with(|| other.area.total_cmp(&self.area))
            .then_with(|| self.center.x.total_cmp(&other.center.x))
            .then_with(|| self.center.y.total_cmp(&other.center.y))
            .then_with(|| self.center.z.total_cmp(&other.center.z))
    }
}

fn coordinates(vector: Vec3) -> [f64; 3] {
    [vector.x, vector.y, vector.z]
}
