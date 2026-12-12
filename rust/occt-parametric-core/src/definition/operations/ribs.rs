//! Ribs grown from planar profiles.

use super::*;
use std::collections::HashSet;

/// Extrudes a planar rib region normally by positive thickness into one solid.
/// OpenStrip explicitly closes an open profile; direction is dimensionless.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RibOperation {
    pub input: String,
    pub profile: String,
    pub thickness: ScalarExpr,
    pub direction: VectorExpr,
    #[serde(default)]
    pub thickness_mode: RibThicknessMode,
    #[serde(default)]
    pub profile_mode: RibProfileMode,
}

impl OperationDefinition for RibOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input, &self.profile]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.thickness, names);
        collect_vector_parameters(&self.direction, names);
        match &self.profile_mode {
            RibProfileMode::Closed => {}
            RibProfileMode::OpenStrip { offset } => collect_vector_parameters(offset, names),
            RibProfileMode::OpenToNext {
                direction,
                maximum_length,
            } => {
                collect_vector_parameters(direction, names);
                collect_scalar_parameters(maximum_length, names);
            }
        }
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
