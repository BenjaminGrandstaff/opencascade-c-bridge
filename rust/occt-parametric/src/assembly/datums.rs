//! Resolves assembly datums from component-local geometry before placing them.
use super::*;

type Planes = HashMap<String, Result<ResolvedDatum, ModelError>>;

/// Cache for one candidate's resolved parameters and feature geometry. Local
/// datums stay valid while the placement solver moves the instances.
pub struct AssemblyDatums<'session> {
    session: &'session Session,
    planes: HashMap<String, Result<Planes, ModelError>>,
}

impl<'session> AssemblyDatums<'session> {
    pub fn new(session: &'session Session) -> Self {
        Self {
            session,
            planes: HashMap::new(),
        }
    }

    /// Includes dependencies of offset and angled datum planes.
    pub fn requires_geometry(definition: &FamilyDefinition, datum: &str) -> bool {
        datum_chain(&datum_index(&definition.datums), datum)
            .iter()
            .any(|datum| {
                datum.kind.faces().is_some() || matches!(datum.kind, DatumKind::PathPlane { .. })
            })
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
        let planes = self
            .planes
            .entry(endpoint.instance.clone())
            .or_insert_with(|| {
                // A later feature can fail without invalidating a datum on an imported source.
                let (generated, _) = partial_geometry(&part, self.session)?;
                Ok(part
                    .datum_planes(self.session, &generated)?
                    .into_iter()
                    .collect())
            });
        let result = match planes {
            Ok(planes) => planes.get(&endpoint.datum).cloned().unwrap_or_else(|| {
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
