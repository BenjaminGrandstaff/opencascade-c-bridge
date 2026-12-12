//! Primitive solids and the helix wire.

use super::*;
use std::collections::HashSet;

/// The fields of a `box` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BoxOperation {
    pub origin: VectorExpr,
    pub size: VectorExpr,
}

/// The fields of a `cylinder` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CylinderOperation {
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub radius: ScalarExpr,
    pub height: ScalarExpr,
}

/// Full cone/frustum. Radii are nonnegative (not both zero), height positive.
/// Equal radii produce a cylinder; origin is the base center.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ConeOperation {
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub base_radius: ScalarExpr,
    pub top_radius: ScalarExpr,
    pub height: ScalarExpr,
}

/// Full sphere with length-valued center and positive radius.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SphereOperation {
    pub center: VectorExpr,
    pub radius: ScalarExpr,
}

/// An open helical wire about the axis through the length-valued `origin`
/// along the dimensionless `axis`, starting at `origin + radius * start`
/// (`start` is made perpendicular to the axis) and rising the length
/// `pitch` per turn for the dimensionless `turns` (fractional allowed, at
/// most 10,000). Right-handed unless `left_handed`. Use it as a `Sweep`
/// path with `SweepOrientation::Binormal` along the axis for springs and
/// coils (schema 82).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HelixOperation {
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub start: VectorExpr,
    pub radius: ScalarExpr,
    pub pitch: ScalarExpr,
    pub turns: ScalarExpr,
    #[serde(default)]
    pub left_handed: bool,
}

impl OperationDefinition for BoxOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.size, names);
    }
}

impl OperationDefinition for CylinderOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.radius, names);
        collect_scalar_parameters(&self.height, names);
    }
}

impl OperationDefinition for ConeOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.base_radius, names);
        collect_scalar_parameters(&self.top_radius, names);
        collect_scalar_parameters(&self.height, names);
    }
}

impl OperationDefinition for SphereOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.center, names);
        collect_scalar_parameters(&self.radius, names);
    }
}

impl OperationDefinition for HelixOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_vector_parameters(&self.start, names);
        collect_scalar_parameters(&self.radius, names);
        collect_scalar_parameters(&self.pitch, names);
        collect_scalar_parameters(&self.turns, names);
    }
}
