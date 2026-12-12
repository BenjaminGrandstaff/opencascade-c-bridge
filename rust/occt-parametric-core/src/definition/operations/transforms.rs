//! Rigid moves and uniform scaling.

use super::*;
use std::collections::HashSet;

/// The fields of a `translate` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TranslateOperation {
    pub input: String,
    pub offset: VectorExpr,
}

/// The fields of a `rotate` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RotateOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub angle_radians: ScalarExpr,
}

/// Reflect the input geometry across a plane; origin is length-valued,
/// normal dimensionless and finite/nonzero. Produces the reflected part only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MirrorOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub normal: VectorExpr,
}

/// Uniform positive scaling about a length-valued centre. Factor is
/// dimensionless; geometry is scaled while family datums stay explicit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ScaleOperation {
    pub input: String,
    pub center: VectorExpr,
    pub factor: ScalarExpr,
}

impl OperationDefinition for TranslateOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.offset, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for RotateOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.angle_radians, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for MirrorOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.normal, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for ScaleOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.center, names);
        collect_scalar_parameters(&self.factor, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
