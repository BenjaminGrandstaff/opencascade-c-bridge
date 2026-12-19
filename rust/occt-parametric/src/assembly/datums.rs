//! Resolves assembly datums from component-local geometry before placing them.
use super::*;

type DatumResults = HashMap<String, Result<ResolvedDatum, ModelError>>;

/// Analytic geometry of a circular rim, in the component's own coordinates.
pub struct CircularEdgeGeometry {
    pub center: Vec3,
    pub direction: Vec3,
    pub radius_mm: f64,
}

/// Resolves an OCCT circular edge using its analytic radius and derivatives.
pub fn circular_edge_geometry(
    session: &Session,
    edge: &Shape<'_>,
) -> Result<Option<CircularEdgeGeometry>, ModelError> {
    let Some(radius_mm) = session.edge_circle_radius(edge)? else {
        return Ok(None);
    };
    let (point, tangent) = session.path_station(edge, 0.5)?;
    let inward = unit(session.curve_curvature_at(edge, point)?)?;
    Ok(Some(CircularEdgeGeometry {
        center: add(point, scale(inward, radius_mm)),
        direction: unit(cross(tangent, inward))?,
        radius_mm,
    }))
}

/// Cache for one candidate's resolved parameters and feature geometry. Local
/// datums stay valid while the placement solver moves the instances.
pub struct AssemblyDatums<'session> {
    session: &'session Session,
    resolved: HashMap<String, Result<DatumResults, ModelError>>,
}

impl<'session> AssemblyDatums<'session> {
    pub fn new(session: &'session Session) -> Self {
        Self {
            session,
            resolved: HashMap::new(),
        }
    }

    /// Includes dependencies of offset and angled datum planes.
    pub fn requires_geometry(definition: &FamilyDefinition, datum: &str) -> bool {
        datum_chain(&datum_index(&definition.datums), datum)
            .iter()
            .any(|datum| datum.kind.faces().is_some() || datum.kind.circular_edge().is_some())
    }

    pub fn local(
        &mut self,
        graph: &InstanceGraph<'_>,
        endpoint: &DatumRef,
    ) -> Result<ResolvedDatum, ModelError> {
        let part = graph.resolve(&endpoint.instance)?;
        if !Self::requires_geometry(part.definition, &endpoint.datum) {
            return graph.local_datum(&endpoint.instance, &endpoint.datum);
        }
        let datums = self
            .resolved
            .entry(endpoint.instance.clone())
            .or_insert_with(|| {
                // A later feature can fail without invalidating a datum on an imported source.
                let (generated, _) = partial_geometry(&part, self.session)?;
                Ok(geometry_datums(&part, self.session, &generated)?
                    .into_iter()
                    .collect())
            });
        let result = match datums {
            Ok(datums) => datums.get(&endpoint.datum).cloned().unwrap_or_else(|| {
                Err(ModelError::new(format!(
                    "unknown geometry datum '{}'",
                    endpoint.datum
                )))
            }),
            Err(error) => Err(error.clone()),
        };
        result.map_err(|error| {
            error.context(&format!("datum '{}/{}'", endpoint.instance, endpoint.datum))
        })
    }

    pub fn placed(
        &mut self,
        graph: &InstanceGraph<'_>,
        endpoint: &DatumRef,
    ) -> Result<ResolvedDatum, ModelError> {
        graph.place_datum(&endpoint.instance, self.local(graph, endpoint)?)
    }

    pub fn check(
        &mut self,
        graph: &InstanceGraph<'_>,
        relationship: &AssemblyRelationship,
    ) -> Result<RelationshipCheck, ModelError> {
        graph.check_relationship_with(relationship, &mut |graph, endpoint| {
            self.local(graph, endpoint)
        })
    }
}
