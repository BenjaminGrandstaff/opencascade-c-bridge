//! Lofts through sections and saved profiles.

use super::*;
use std::collections::HashSet;

/// A solid through two or more sections with equal point counts. `smooth`
/// interpolates each section as one B-spline with a corner only at its
/// first point (an airfoil trailing edge); otherwise sections are
/// polygons. `ruled` keeps straight lines between sections.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LoftOperation {
    pub sections: Vec<LoftSection>,
    pub smooth: bool,
    pub ruled: bool,
}

/// Solid loft through ordered saved planar sketch faces/wires, retaining
/// native boundary curves. Faces must have exactly one boundary wire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProfileLoftOperation {
    #[schemars(length(min = 2, max = 1000))]
    pub profiles: Vec<String>,
    /// Each inner track supplies one simple profile for every outer station.
    #[serde(default)]
    #[schemars(length(max = 100))]
    pub holes: Vec<Vec<String>>,
    #[serde(default)]
    pub ruled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_constraint: Option<Box<LoftEndConstraint>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_constraint: Option<Box<LoftEndConstraint>>,
    /// Profile IDs mapped to exact seam/traversal overrides. Requires end constraints.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub correspondence: std::collections::BTreeMap<String, LoftProfileAlignment>,
}

impl OperationDefinition for LoftOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_loft_parameters(&self.sections, names);
    }
}

impl OperationDefinition for ProfileLoftOperation {
    fn dependencies(&self) -> Vec<&str> {
        self.profiles
            .iter()
            .chain(self.holes.iter().flatten())
            .map(String::as_str)
            .collect()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for alignment in self.correspondence.values() {
            for point in alignment.start_point.iter().chain(&alignment.split_points) {
                collect_vector_parameters(point, names);
            }
        }
        for constraint in self
            .start_constraint
            .iter()
            .chain(self.end_constraint.iter())
        {
            if let Some(direction) = &constraint.direction {
                collect_vector_parameters(direction, names);
            }
            collect_scalar_parameters(&constraint.magnitude, names);
        }
    }
}
