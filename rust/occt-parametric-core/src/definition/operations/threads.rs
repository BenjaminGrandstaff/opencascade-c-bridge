//! Modeled screw threads.

use super::*;
use std::collections::HashSet;

/// A modeled 60° screw thread (ISO 68-1 basic profile) cut into `input`
/// about the axis through the length-valued `origin`, running the length
/// `length` along the dimensionless `axis`. External threads cut a rod of
/// `major_diameter`; internal threads cut a hole of the minor diameter
/// (`major_diameter` − 2 · 5H/8, H = √3/2 · `pitch`) out to the major
/// diameter. Right-handed unless `left_handed` (schema 84). An optional
/// `runout` adds that axial length after `length` over which the groove
/// leaves the material, fading to zero depth (schema 114).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ThreadOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub major_diameter: ScalarExpr,
    pub pitch: ScalarExpr,
    pub length: ScalarExpr,
    #[serde(default)]
    pub internal: bool,
    #[serde(default)]
    pub left_handed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runout: Option<ScalarExpr>,
    /// A Unified (ASME B1.1) series and class the thread represents
    /// (schema 152): the major diameter and pitch must be a size of its
    /// series and the class must match the side. The cut profile stays
    /// the basic profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unified: Option<crate::screw_threads::UnifiedThreadSpec>,
}

impl OperationDefinition for ThreadOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.major_diameter, names);
        collect_scalar_parameters(&self.pitch, names);
        collect_scalar_parameters(&self.length, names);
        if let Some(runout) = &self.runout {
            collect_scalar_parameters(runout, names);
        }
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
