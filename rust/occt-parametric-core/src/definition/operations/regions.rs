//! Planar regions from outer and inner boundaries.

use super::*;
use std::collections::HashSet;

/// One planar face with strictly contained, disjoint inner boundaries.
/// Inputs are closed planar wires or single-boundary planar faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlanarRegionOperation {
    pub outer: String,
    #[schemars(length(min = 1, max = 100))]
    pub holes: Vec<String>,
}

impl OperationDefinition for PlanarRegionOperation {
    fn dependencies(&self) -> Vec<&str> {
        std::iter::once(self.outer.as_str())
            .chain(self.holes.iter().map(String::as_str))
            .collect()
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}
}
