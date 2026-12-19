//! Reviewable face or bore-rim choices for a failed STEP-backed mate endpoint.
use super::*;
use occt_bridge::{Shape, ShapeType, Vec3};

const MAX_TARGETS: usize = 4;
const MAX_CANDIDATES: usize = 8;
const TOPOLOGY_SCAN_LIMIT: usize = 2048;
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
        let (input, selector) = match &datum.kind {
            DatumKind::FacePlane { input, face, .. } => {
                (input, Selector::Face(face.as_ref().clone()))
            }
            DatumKind::CircularEdgeAxis { input, edge } => {
                (input, Selector::Edge(edge.as_ref().clone()))
            }
            _ => return None,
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
        let accepted_datum = self.accepted.as_ref().and_then(|accepted| {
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
            let shape_type = selector.shape_type();
            let total = self.session.subshape_count(shape, shape_type)?;
            if total > TOPOLOGY_SCAN_LIMIT {
                return Err(ModelError::new(format!(
                    "STEP output has {total} {shape_type:?} subshapes; guided repair scans up to {TOPOLOGY_SCAN_LIMIT}"
                )));
            }
            let (source, shapes) = match selector.select(&part, self.session, &generated, input) {
                Ok(matches) if !matches.is_empty() => ("selector_matches", matches),
                _ => ("step_output", self.session.subshapes(shape, shape_type)?),
            };
            let mut found = Vec::new();
            for shape in shapes {
                if let Some(candidate) = Candidate::measure(self.session, shape, shape_type)? {
                    found.push(candidate);
                }
            }
            found.sort_by(|left, right| left.cmp(right, accepted_datum));
            let mut candidates = Vec::new();
            for candidate in found.iter().take(MAX_CANDIDATES) {
                let selector = candidate.selector();
                let mut choice = candidate.report();
                let selected = selector.select(&part, self.session, &generated, input);
                if let Ok(selected) = selected
                    && let [shape] = selected.as_slice()
                    && self.session.is_same(shape, &candidate.shape)?
                {
                    let kind = match (&datum.kind, selector) {
                        (DatumKind::FacePlane { distance, .. }, Selector::Face(face)) => {
                            DatumKind::FacePlane {
                                input: input.clone(),
                                face: Box::new(face),
                                distance: distance.clone(),
                            }
                        }
                        (_, Selector::Edge(edge)) => DatumKind::CircularEdgeAxis {
                            input: input.clone(),
                            edge: Box::new(edge),
                        },
                        _ => unreachable!("face measurement retains the datum kind"),
                    };
                    let replacement = DatumDefinition {
                        id: datum.id.clone(),
                        kind,
                    };
                    choice["change"] = match original_datum {
                        Some(expected) => {
                            json!({"action": "replace_datum", "family": part.definition.id, "expected": expected, "datum": replacement})
                        }
                        None => {
                            json!({"action": "add_datum", "family": part.definition.id, "datum": replacement})
                        }
                    };
                } else {
                    choice["message"] =
                        json!("a centroid selector does not uniquely identify this candidate");
                }
                candidates.push(choice);
            }
            row["source"] = json!(source);
            row["candidate_count"] = json!(found.len());
            row["candidates"] = json!(candidates);
            Ok::<_, ModelError>(())
        })();
        if let Err(error) = result {
            row["message"] = json!(error.message);
        }
        Some(row)
    }
}

enum Selector {
    Face(FaceSelector),
    Edge(EdgeSelector),
}

impl Selector {
    fn shape_type(&self) -> ShapeType {
        match self {
            Self::Face(_) => ShapeType::Face,
            Self::Edge(_) => ShapeType::Edge,
        }
    }

    fn select<'session>(
        &self,
        part: &PartInstance<'_>,
        session: &'session Session,
        generated: &GeneratedResult<'session>,
        input: &str,
    ) -> Result<Vec<Shape<'session>>, ModelError> {
        match self {
            Self::Face(face) => part.select_faces(session, generated, input, face),
            Self::Edge(edge) => part.select_edges(session, generated, input, edge),
        }
    }
}

struct Candidate<'session> {
    center: Vec3,
    direction: Vec3,
    centroid: Vec3,
    measure: Measure,
    shape: Shape<'session>,
}

enum Measure {
    Area(f64),
    Radius(f64),
}

impl Candidate<'_> {
    fn measure<'session>(
        session: &Session,
        shape: Shape<'session>,
        shape_type: ShapeType,
    ) -> Result<Option<Candidate<'session>>, ModelError> {
        if shape_type == ShapeType::Edge {
            let Some(circle) = circular_edge_geometry(session, &shape)? else {
                return Ok(None);
            };
            return Ok(Some(Candidate {
                center: circle.center,
                direction: circle.direction,
                centroid: session.center_of_mass(&shape)?,
                measure: Measure::Radius(circle.radius_mm),
                shape,
            }));
        }
        if !session.face_is_planar(&shape)? {
            return Ok(None);
        }
        let center = session.center_of_mass(&shape)?;
        Ok(Some(Candidate {
            center,
            direction: session.face_normal(&shape)?,
            centroid: center,
            measure: Measure::Area(session.surface_area(&shape)?),
            shape,
        }))
    }

    fn report(&self) -> Value {
        let center = coordinates(self.center);
        let direction = coordinates(self.direction);
        match self.measure {
            Measure::Area(area) => {
                json!({"center_mm": center, "normal": direction, "area_mm2": area})
            }
            Measure::Radius(radius) => {
                json!({"center_mm": center, "axis_direction": direction, "radius_mm": radius})
            }
        }
    }

    fn selector(&self) -> Selector {
        let center = self.centroid;
        let target = VectorExpr::Literal(VectorQuantity::lengths(
            center.x,
            center.y,
            center.z,
            LengthUnit::Millimeter,
        ));
        let mm = |value| ScalarExpr::Literal(Quantity::length(value, LengthUnit::Millimeter));
        let maximum_distance = mm(SELECTOR_TOLERANCE_MM);
        match self.measure {
            Measure::Area(_) => Selector::Face(FaceSelector::NearestCenter {
                target,
                maximum_distance,
            }),
            Measure::Radius(radius) => Selector::Edge(EdgeSelector::Intersection(vec![
                EdgeSelector::NearestCenter {
                    target,
                    maximum_distance,
                },
                EdgeSelector::CircularRadius {
                    minimum: mm((radius - SELECTOR_TOLERANCE_MM).max(0.0)),
                    maximum: mm(radius + SELECTOR_TOLERANCE_MM),
                },
            ])),
        }
    }

    fn cmp(&self, other: &Self, accepted: Option<ResolvedDatum>) -> std::cmp::Ordering {
        let alignment = |candidate: &Self, direction: Vec3, unoriented: bool| {
            let dot = candidate.direction.x * direction.x
                + candidate.direction.y * direction.y
                + candidate.direction.z * direction.z;
            if unoriented { dot.abs() } else { dot }
        };
        let distance = |candidate: &Self, origin: Vec3| {
            (candidate.center.x - origin.x)
                .hypot(candidate.center.y - origin.y)
                .hypot(candidate.center.z - origin.z)
        };
        let relative = match accepted {
            Some(ResolvedDatum::Plane { origin, normal }) => Some((origin, normal, false)),
            Some(ResolvedDatum::Axis { origin, direction }) => Some((origin, direction, true)),
            _ => None,
        };
        let ordering = relative.map_or(
            std::cmp::Ordering::Equal,
            |(origin, direction, unoriented)| {
                alignment(other, direction, unoriented)
                    .total_cmp(&alignment(self, direction, unoriented))
                    .then_with(|| distance(self, origin).total_cmp(&distance(other, origin)))
            },
        );
        ordering
            .then_with(|| match (&self.measure, &other.measure) {
                (Measure::Area(left), Measure::Area(right)) => right.total_cmp(left),
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| self.center.x.total_cmp(&other.center.x))
            .then_with(|| self.center.y.total_cmp(&other.center.y))
            .then_with(|| self.center.z.total_cmp(&other.center.z))
    }
}

fn coordinates(vector: Vec3) -> [f64; 3] {
    [vector.x, vector.y, vector.z]
}
