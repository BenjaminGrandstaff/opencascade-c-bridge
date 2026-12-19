//! Assembly semantics: named datums, datum relationships, configurations,
//! and materials.

use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub mod balance;
pub mod collisions;
pub use balance::{BalancePosition, ChordReference, MaterialMassProperties};
pub mod planform;
pub use planform::{MeanAerodynamicChord, PlanformStation, SymmetricWingPlanform};
pub mod configurations;
pub mod datum_planes;
pub use datum_planes::*;
pub mod geometry;
pub mod joints;
pub mod mass_properties;
pub mod materials;
pub mod motion;
pub mod requirements;
pub mod step_export;
pub use step_export::{Rigid, compose, rigid};

pub use collisions::{
    CollisionOptions, CollisionPairRef, InstanceOutputRef, PairCheck, PairStatus,
};
pub use geometry::*;
pub mod linkage;
pub use linkage::{
    JointBranchEquivalence, JointBranchSearchOptions, JointBranchSearchResult,
    JointBranchSearchStatus, JointSeedAxis, JointSolution, JointSolveOptions, JointVariable,
};

pub use joints::{AssemblyJoint, JointDof, JointKind, JointScalar};
pub use mass_properties::{
    AssemblyMassProperties, ComponentMassProperties, PhysicalMassProperties,
};
use materials::*;
pub use motion::{
    ClosedMotionOptions, ClosedMotionResult, ContinuousCollisionOptions, ContinuousMotionResult,
    ContinuousPairResult, ContinuousStatus, JointMotionSolution, JointMotionStatus, JointPosition,
    MAX_MOTION_SAMPLES, MotionResult, MotionSample, MotionSampleResult, MotionStudy,
};

/// Linear tolerance, in millimeters, for relationship checks.
pub const RELATIONSHIP_LINEAR_TOLERANCE: f64 = 1e-6;

/// Angular tolerance, in radians, for relationship checks.
pub const RELATIONSHIP_ANGULAR_TOLERANCE: f64 = 1e-9;

/// Per-model tolerances used to solve and check assembly relationships.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RelationshipTolerances {
    pub linear_millimeters: f64,
    pub angular_radians: f64,
}

impl Default for RelationshipTolerances {
    fn default() -> Self {
        Self {
            linear_millimeters: RELATIONSHIP_LINEAR_TOLERANCE,
            angular_radians: RELATIONSHIP_ANGULAR_TOLERANCE,
        }
    }
}

impl RelationshipTolerances {
    fn validate(self) -> Result<(), ModelError> {
        if !(self.linear_millimeters.is_finite() && self.linear_millimeters > 0.0) {
            return Err(ModelError::new(
                "relationship linear tolerance must be finite and positive",
            ));
        }
        if !(self.angular_radians.is_finite() && self.angular_radians > 0.0) {
            return Err(ModelError::new(
                "relationship angular tolerance must be finite and positive",
            ));
        }
        Ok(())
    }

    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// A named reference point, axis, or plane defined in a family's local
/// coordinates from parameter expressions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DatumDefinition {
    pub id: String,
    pub kind: DatumKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DatumKind {
    Point {
        origin: VectorExpr,
    },
    Axis {
        origin: VectorExpr,
        direction: VectorExpr,
    },
    /// Axis through the center of one analytic circular edge, such as a bore rim.
    CircularEdgeAxis {
        input: String,
        edge: Box<EdgeSelector>,
    },
    Plane {
        origin: VectorExpr,
        normal: VectorExpr,
    },
    /// A plane moved along a base plane's normal by `distance` (schema 165).
    OffsetPlane {
        base: PlaneBase,
        distance: ScalarExpr,
    },
    /// A base plane turned by `angle_radians` about `hinge`, a direction in
    /// the base plane through its origin; positive turns the normal toward
    /// hinge × normal (schema 165).
    AnglePlane {
        base: PlaneBase,
        hinge: VectorExpr,
        angle_radians: ScalarExpr,
    },
    /// The plane of the one planar face `face` selects on feature output
    /// `input`, moved `distance` along its outward normal. It follows the
    /// face as the model regenerates (schema 165).
    FacePlane {
        input: String,
        face: Box<FaceSelector>,
        distance: ScalarExpr,
    },
    /// The plane halfway between two parallel planar faces of `input`,
    /// with the first face's normal (schema 165).
    Midplane {
        input: String,
        first: Box<FaceSelector>,
        second: Box<FaceSelector>,
    },
    /// The plane through three points, with normal (second - first) ×
    /// (third - first) (schema 165).
    ThreePointPlane {
        first: VectorExpr,
        second: VectorExpr,
        third: VectorExpr,
    },
    /// The plane normal to the path (an edge or wire output `input`) at
    /// `position`, a fraction in [0, 1] of the path's length from its start,
    /// facing along the path (schema 175). A profile sketch on it follows
    /// the path as constraints or parameters move and turn the path.
    PathPlane {
        input: String,
        position: ScalarExpr,
    },
}

/// A datum in model coordinates: millimeters and unit directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResolvedDatum {
    Point { origin: Vec3 },
    Axis { origin: Vec3, direction: Vec3 },
    Plane { origin: Vec3, normal: Vec3 },
}

impl DatumKind {
    /// Evaluates a datum that needs neither another datum nor model
    /// geometry. Use [`resolve_datum`] for planes built on other datums or
    /// on faces.
    pub fn evaluate(
        &self,
        parameters: &HashMap<String, ParameterValue>,
    ) -> Result<ResolvedDatum, ModelError> {
        self.resolve(
            parameters,
            &|id| {
                Err(ModelError::new(format!(
                    "plane is built on datum '{id}'; resolve it with the family's datums"
                )))
            },
            &NoFaces,
        )
    }
}

impl ResolvedDatum {
    pub fn transformed(self, placement: &NormalizedPlacement) -> Self {
        let point = |value| transform_point(value, placement);
        let direction = |value| rotate_by(value, placement);
        match self {
            Self::Point { origin } => Self::Point {
                origin: point(origin),
            },
            Self::Axis {
                origin,
                direction: axis,
            } => Self::Axis {
                origin: point(origin),
                direction: direction(axis),
            },
            Self::Plane { origin, normal } => Self::Plane {
                origin: point(origin),
                normal: direction(normal),
            },
        }
    }
}

/// Datum ids must be unique, and every datum must evaluate with the family
/// defaults to the right dimensions and a nonzero direction.
pub fn validate_datums(definition: &FamilyDefinition) -> Result<(), ModelError> {
    insert_unique_ids(
        &mut HashSet::new(),
        definition.datums.iter().map(|datum| datum.id.as_str()),
        "datum ids must be nonempty and unique",
    )?;
    if definition.datums.is_empty() {
        return Ok(());
    }
    let parameters = resolve_parameters(definition, &HashMap::new())?;
    let datums = datum_index(&definition.datums);
    for datum in &definition.datums {
        // Faces resolve only with geometry; a stand-in face still checks the
        // expressions, base chains and cycles.
        resolve_datum(&datums, &datum.id, &parameters, &StandInFaces)
            .map_err(|error| ModelError::new(format!("datum '{}': {}", datum.id, error.message)))?;
    }
    Ok(())
}

/// Names one datum on one instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DatumRef {
    pub instance: String,
    pub datum: String,
}

impl DatumRef {
    pub fn new(instance: impl Into<String>, datum: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
            datum: datum.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    /// Points meet; a point lies on an axis or plane; axes are collinear;
    /// planes are coplanar; an axis lies in a plane.
    Coincident,
    /// Axes or plane normals are parallel; an axis is parallel to a plane.
    Parallel,
    /// Axes or plane normals are perpendicular; an axis is normal to a plane.
    Perpendicular,
    /// Separation between points, a point and an axis or plane, or parallel
    /// axes or planes.
    Distance(Quantity),
}

/// Design intent between two instance datums. Relationships are recorded and
/// checked against the current placements; they do not move instances.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AssemblyRelationship {
    pub id: String,
    pub kind: RelationKind,
    pub first: DatumRef,
    pub second: DatumRef,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RelationshipCheck {
    pub id: String,
    pub satisfied: bool,
    /// Linear deviation in millimeters, when the relationship constrains position.
    pub linear_residual: Option<f64>,
    /// Angular deviation in radians, when the relationship constrains direction.
    pub angular_residual: Option<f64>,
}

/// A named variant layered over the base assembly.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Configuration {
    pub id: String,
    /// Per-instance overrides applied after the instance's own overrides and
    /// inherited by its clones like ordinary overrides.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, BTreeMap<String, ParameterValue>>,
    /// Instances left out of graph regeneration in this configuration.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub suppressed: BTreeSet<String>,
    /// Local instance placements, replacing the base placement for this variant.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub placements: BTreeMap<String, Placement>,
    /// By relationship ID. A definition adds or replaces a mate, and null
    /// disables a mate inherited from the base assembly.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub relationships: BTreeMap<String, Option<AssemblyRelationship>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Material {
    pub id: String,
    pub name: String,
    pub density_kg_per_cubic_meter: f64,
}

/// A graph-level rule evaluated after every requested instance is generated.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssemblyVerificationRule {
    MassRange {
        instance: String,
        output: String,
        minimum_kilograms: f64,
        maximum_kilograms: f64,
    },
    DatumClearance {
        first: DatumRef,
        second: DatumRef,
        minimum: Quantity,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum: Option<Quantity>,
    },
    RelationshipSatisfied {
        relationship: String,
    },
    /// No two of these outputs overlap by more than roundoff. Touching within
    /// the model's linear tolerance is allowed. Exact BREP checks.
    NoInterference {
        outputs: OutputSet,
    },
    /// Every pair is at least `minimum` apart (a length); interference and
    /// contact also fail. Pairs are taken within `first`, or only between
    /// `first` and `second` when `second` is given. Exact BREP checks.
    MinimumClearance {
        first: OutputSet,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        second: Option<OutputSet>,
        minimum: Quantity,
    },
}

/// The placed instance outputs an assembly rule applies to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutputSet {
    /// These outputs, at most one per instance.
    Explicit(Vec<InstanceOutputRef>),
    /// The named output of every generated, unsuppressed instance that has it.
    /// Stores one name regardless of instance count; matching nothing fails.
    AllWithOutput(String),
}

impl OutputSet {
    pub fn names(&self, instance: &str) -> bool {
        match self {
            Self::Explicit(outputs) => outputs.iter().any(|output| output.instance == instance),
            Self::AllWithOutput(_) => false,
        }
    }
}

/// Stable assembly intent with the same priority semantics as family
/// requirements, but evaluated with instance, datum, and material context.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AssemblyRequirement {
    pub id: String,
    pub version: u32,
    pub kind: RequirementKind,
    pub priority: RequirementPriority,
    pub statement: String,
    pub rule: AssemblyVerificationRule,
    pub provenance: String,
}

/// Relationships, configurations, and materials of one instance graph.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AssemblySemantics {
    /// Tolerances used by every relationship in this model.
    #[serde(default, skip_serializing_if = "RelationshipTolerances::is_default")]
    pub tolerances: RelationshipTolerances,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requirements: Vec<AssemblyRequirement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<AssemblyRelationship>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub configurations: Vec<Configuration>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<Material>,
    /// Frame id to joint; an absent entry retains ordinary rest placement.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub joints: BTreeMap<String, AssemblyJoint>,
    /// Instance id to material id. Clones inherit their source's material.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub material_assignments: BTreeMap<String, String>,
    /// Optional glTF appearance, keyed by a declared material id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub material_appearances: BTreeMap<String, MaterialAppearance>,
    /// Evaluation state only; documents always describe the base graph.
    #[serde(skip)]
    pub active_configuration: Option<String>,
}

impl AssemblySemantics {
    fn configuration(&self, id: &str) -> Option<&Configuration> {
        self.configurations
            .iter()
            .find(|configuration| configuration.id == id)
    }

    fn active(&self) -> Option<&Configuration> {
        self.active_configuration
            .as_deref()
            .and_then(|id| self.configuration(id))
    }

    /// Overrides the active configuration adds to one instance.
    pub fn configured_overrides(
        &self,
        instance: &str,
    ) -> Option<&BTreeMap<String, ParameterValue>> {
        self.active()?.overrides.get(instance)
    }

    pub fn configured_placement(&self, instance: &str) -> Option<Placement> {
        self.active()?.placements.get(instance).copied()
    }

    /// A configured mate replacement, addition, or explicit disable.
    pub fn configured_relationship(&self, id: &str) -> Option<&Option<AssemblyRelationship>> {
        self.active()?.relationships.get(id)
    }

    /// Base order is preserved, followed by new mates ordered by mate ID.
    pub fn effective_relationships(&self) -> Vec<&AssemblyRelationship> {
        let Some(configuration) = self
            .active()
            .filter(|entry| !entry.relationships.is_empty())
        else {
            return self.relationships.iter().collect();
        };
        let inherited: HashSet<&str> = self
            .relationships
            .iter()
            .map(|mate| mate.id.as_str())
            .collect();
        self.relationships
            .iter()
            .filter_map(|mate| match configuration.relationships.get(&mate.id) {
                Some(replacement) => replacement.as_ref(),
                None => Some(mate),
            })
            .chain(configuration.relationships.iter().filter_map(|(id, mate)| {
                (!inherited.contains(id.as_str()))
                    .then_some(mate.as_ref())
                    .flatten()
            }))
            .collect()
    }

    pub fn relationship_disabled(&self, id: &str) -> bool {
        self.configured_relationship(id)
            .is_some_and(Option::is_none)
    }

    pub fn declares_relationship(&self, id: &str) -> bool {
        self.relationships.iter().any(|mate| mate.id == id)
            || self
                .configurations
                .iter()
                .any(|entry| entry.relationships.get(id).is_some_and(Option::is_some))
    }

    pub fn effective_relationship(&self, id: &str) -> Option<&AssemblyRelationship> {
        match self.configured_relationship(id) {
            Some(mate) => mate.as_ref(),
            None => self.relationships.iter().find(|mate| mate.id == id),
        }
    }

    pub fn configuration_suppresses(&self, instance: &str) -> bool {
        self.active()
            .is_some_and(|configuration| configuration.suppressed.contains(instance))
    }

    /// What in the assembly semantics names this instance, if anything.
    pub fn reference_to(&self, instance: &str) -> Option<String> {
        if let Some(requirement) =
            self.requirements
                .iter()
                .find(|requirement| match &requirement.rule {
                    AssemblyVerificationRule::MassRange {
                        instance: target, ..
                    } => target == instance,
                    AssemblyVerificationRule::DatumClearance { first, second, .. } => {
                        first.instance == instance || second.instance == instance
                    }
                    AssemblyVerificationRule::RelationshipSatisfied { .. } => false,
                    AssemblyVerificationRule::NoInterference { outputs } => outputs.names(instance),
                    AssemblyVerificationRule::MinimumClearance { first, second, .. } => {
                        first.names(instance)
                            || second.as_ref().is_some_and(|second| second.names(instance))
                    }
                })
        {
            return Some(format!("assembly requirement '{}'", requirement.id));
        }
        if let Some(relationship) = self.relationships.iter().find(|relationship| {
            relationship.first.instance == instance || relationship.second.instance == instance
        }) {
            return Some(format!("relationship '{}'", relationship.id));
        }
        if let Some(configuration) =
            self.configurations.iter().find(|configuration| {
                configuration.overrides.contains_key(instance)
                    || configuration.suppressed.contains(instance)
                    || configuration.placements.contains_key(instance)
                    || configuration.relationships.values().flatten().any(|mate| {
                        mate.first.instance == instance || mate.second.instance == instance
                    })
            })
        {
            return Some(format!("configuration '{}'", configuration.id));
        }
        self.material_assignments
            .contains_key(instance)
            .then(|| "a material assignment".to_owned())
    }
}

impl<'definition> InstanceGraph<'definition> {
    pub fn assembly(&self) -> &AssemblySemantics {
        &self.assembly
    }

    pub fn relationship_tolerances(&self) -> RelationshipTolerances {
        self.assembly.tolerances
    }

    /// Changes the tolerances used to solve and check every relationship.
    pub fn set_relationship_tolerances(
        &mut self,
        tolerances: RelationshipTolerances,
    ) -> Result<(), ModelError> {
        tolerances.validate()?;
        self.assembly.tolerances = tolerances;
        Ok(())
    }

    // ---- datums

    /// A family datum of an instance in model coordinates, after the
    /// instance's parameters, placement, and enclosing frames.
    pub fn datum(&self, instance: &str, datum: &str) -> Result<ResolvedDatum, ModelError> {
        self.place_datum(instance, self.local_datum(instance, datum)?)
    }

    /// Evaluates a datum in the component's own coordinates.
    pub fn local_datum(&self, instance: &str, datum: &str) -> Result<ResolvedDatum, ModelError> {
        self.local_datum_with_faces(instance, datum, &NoFaces)
    }

    fn local_datum_with_faces(
        &self,
        instance: &str,
        datum: &str,
        faces: &dyn PlaneFaces,
    ) -> Result<ResolvedDatum, ModelError> {
        let part = self.resolve(instance)?;
        let definition = part.definition;
        let declaration = definition
            .datums
            .iter()
            .find(|candidate| candidate.id == datum)
            .ok_or_else(|| {
                ModelError::new(format!("unknown datum '{datum}' on instance '{instance}'"))
            })?;
        let parameters = part.resolved_parameters()?;
        declaration.kind.resolve(
            &parameters,
            &|base| resolve_datum(&datum_index(&definition.datums), base, &parameters, faces),
            faces,
        )
    }

    /// Transforms a resolved component-local datum through its instance and frames.
    pub fn place_datum(
        &self,
        instance: &str,
        mut value: ResolvedDatum,
    ) -> Result<ResolvedDatum, ModelError> {
        let resolved = self.resolve_with_placement(instance)?;
        for placement in std::iter::once(resolved.placement).chain(resolved.frames) {
            value = value.transformed(&placement.normalized()?);
        }
        Ok(value)
    }

    /// Point `local`, in an instance's own model coordinates, after the
    /// instance's placement and enclosing frames (as [`Self::datum`] places
    /// datums).
    pub fn instance_point(&self, instance: &str, local: Vec3) -> Result<Vec3, ModelError> {
        match self.place_datum(instance, ResolvedDatum::Point { origin: local })? {
            ResolvedDatum::Point { origin } => Ok(origin),
            _ => unreachable!("a placed point stays a point"),
        }
    }

    // ---- relationships

    /// Records a relationship after checking that both datums resolve and the
    /// relationship applies to their kinds.
    pub fn add_relationship(
        &mut self,
        relationship: AssemblyRelationship,
    ) -> Result<(), ModelError> {
        if relationship.id.is_empty()
            || self
                .assembly
                .relationships
                .iter()
                .any(|existing| existing.id == relationship.id)
        {
            return Err(ModelError::new(
                "relationship ids must be nonempty and unique",
            ));
        }
        self.validate_relationship(&relationship)?;
        self.assembly.relationships.push(relationship);
        Ok(())
    }

    pub fn remove_relationship(&mut self, id: &str) -> Result<AssemblyRelationship, ModelError> {
        if let Some(requirement) = self.assembly.requirements.iter().find(|requirement| {
            matches!(
                &requirement.rule,
                AssemblyVerificationRule::RelationshipSatisfied { relationship }
                    if relationship == id
            )
        }) {
            return Err(ModelError::new(format!(
                "relationship '{id}' is referenced by assembly requirement '{}'",
                requirement.id
            )));
        }
        if let Some(configuration) = self
            .assembly
            .configurations
            .iter()
            .find(|entry| entry.relationships.get(id) == Some(&None))
        {
            return Err(ModelError::new(format!(
                "relationship '{id}' is disabled in configuration '{}'",
                configuration.id
            )));
        }
        let index = self
            .assembly
            .relationships
            .iter()
            .position(|relationship| relationship.id == id)
            .ok_or_else(|| ModelError::new(format!("unknown relationship '{id}'")))?;
        Ok(self.assembly.relationships.remove(index))
    }

    /// Checks every relationship against current placements and parameters,
    /// including those of the active configuration.
    pub fn check_relationships(&self) -> Result<Vec<RelationshipCheck>, ModelError> {
        self.assembly
            .effective_relationships()
            .into_iter()
            .map(|relationship| self.check_relationship(relationship))
            .collect()
    }

    pub fn check_relationship(
        &self,
        relationship: &AssemblyRelationship,
    ) -> Result<RelationshipCheck, ModelError> {
        self.check_relationship_with(relationship, &mut |graph, endpoint| {
            graph.local_datum(&endpoint.instance, &endpoint.datum)
        })
    }

    fn validate_relationship(&self, relationship: &AssemblyRelationship) -> Result<(), ModelError> {
        self.check_relationship_with(relationship, &mut |graph, endpoint| {
            graph.local_datum_with_faces(&endpoint.instance, &endpoint.datum, &StandInFaces)
        })?;
        Ok(())
    }

    /// Checks a relationship using component-local datums supplied by the caller.
    pub fn check_relationship_with(
        &self,
        relationship: &AssemblyRelationship,
        local: &mut impl FnMut(&Self, &DatumRef) -> Result<ResolvedDatum, ModelError>,
    ) -> Result<RelationshipCheck, ModelError> {
        let context =
            |error: ModelError| error.context(&format!("relationship '{}'", relationship.id));
        let mut placed =
            |endpoint: &DatumRef| self.place_datum(&endpoint.instance, local(self, endpoint)?);
        let first = placed(&relationship.first).map_err(context)?;
        let second = placed(&relationship.second).map_err(context)?;
        let (linear, angular) = residuals(relationship.kind, first, second).map_err(context)?;
        Ok(RelationshipCheck {
            id: relationship.id.clone(),
            satisfied: linear
                .is_none_or(|value| value <= self.assembly.tolerances.linear_millimeters)
                && angular.is_none_or(|value| value <= self.assembly.tolerances.angular_radians),
            linear_residual: linear,
            angular_residual: angular,
        })
    }

    // ---- document validation

    /// Checks every assembly reference, configuration, and relationship.
    pub fn validate_assembly(&self) -> Result<(), ModelError> {
        self.assembly.tolerances.validate()?;
        self.validate_joints()?;
        let mut ids = HashSet::new();
        for material in &self.assembly.materials {
            validate_material(material)?;
            if !ids.insert(material.id.as_str()) {
                return Err(ModelError::new("material ids must be unique"));
            }
        }
        for (instance, material) in &self.assembly.material_assignments {
            self.require_instance(instance)?;
            self.material(material)?;
        }
        for (material, appearance) in &self.assembly.material_appearances {
            self.material(material)?;
            appearance.validate()?;
        }
        insert_unique_ids(
            &mut HashSet::new(),
            self.assembly
                .configurations
                .iter()
                .map(|configuration| configuration.id.as_str()),
            "configuration ids must be nonempty and unique",
        )?;
        for configuration in &self.assembly.configurations {
            self.validate_configuration(&configuration.id)?;
        }
        insert_unique_ids(
            &mut HashSet::new(),
            self.assembly
                .relationships
                .iter()
                .map(|relationship| relationship.id.as_str()),
            "relationship ids must be nonempty and unique",
        )?;
        for relationship in &self.assembly.relationships {
            self.validate_relationship(relationship)?;
        }
        insert_unique_ids(
            &mut HashSet::new(),
            self.assembly
                .requirements
                .iter()
                .map(|requirement| requirement.id.as_str()),
            "assembly requirement ids must be nonempty, versioned, and unique",
        )?;
        for requirement in &self.assembly.requirements {
            self.validate_assembly_requirement(requirement)?;
        }
        Ok(())
    }
}
