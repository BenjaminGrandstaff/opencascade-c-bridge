//! Whole-body clean-up and splitting.

use super::*;
use std::collections::HashSet;

/// Merges adjacent faces on the same surface, and edges on the same
/// curve, that booleans left split, so later shells, drafts, and
/// selectors see one face per surface. Surfaces match within
/// `linear_tolerance` (a length) and `angular_tolerance` (radians, in
/// (0, pi/2)). Merged faces are recorded as modified, so persistent
/// references follow them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnifyOperation {
    pub input: String,
    pub linear_tolerance: ScalarExpr,
    pub angular_tolerance: ScalarExpr,
}

/// Splits `input` by the infinite plane through the length-valued `origin`
/// with the dimensionless `normal` (schema 120). `keep` selects the side
/// the normal points to (`positive`, the default), the other side, or
/// `both` as one compound. The plane must cross the input: each kept side
/// has positive volume less than the input's, and `both` conserves volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SplitOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub normal: VectorExpr,
    #[serde(default)]
    pub keep: SplitKeep,
}

impl OperationDefinition for UnifyOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.linear_tolerance, names);
        collect_scalar_parameters(&self.angular_tolerance, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for SplitOperation {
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
