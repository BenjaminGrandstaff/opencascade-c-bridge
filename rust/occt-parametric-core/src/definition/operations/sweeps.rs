//! Profiles swept along paths.

use super::*;
use std::collections::HashSet;

/// Sweeps the `profile` output (a wire, or a planar face including holes) along
/// the `path` output (an edge or wire). Place the profile at the path's
/// start, usually across it (a sketch on a `path_plane` datum at
/// position 0 stays there as the path changes). A face or closed wire
/// makes a solid. Holed faces sweep each boundary and subtract the
/// contained inner volumes. Since schema 175 the profile may twist about
/// the path, scale along it, follow a guide rail, or blend through
/// further sections (see [`SweepTwist`], [`SweepScale`], [`SweepGuide`]
/// and [`SweepSection`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SweepOperation {
    pub profile: String,
    pub path: String,
    #[serde(default)]
    pub orientation: SweepOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twist: Option<SweepTwist>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<SweepScale>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<SweepGuide>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 100))]
    pub sections: Vec<SweepSection>,
}

impl OperationDefinition for SweepOperation {
    fn dependencies(&self) -> Vec<&str> {
        [self.profile.as_str(), self.path.as_str()]
            .into_iter()
            .chain(self.guide.iter().map(|guide| guide.input.as_str()))
            .chain(self.sections.iter().map(|section| section.profile.as_str()))
            .collect()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        if let SweepOrientation::Binormal { direction } = &self.orientation {
            collect_vector_parameters(direction, names);
        }
        if let Some(twist) = &self.twist {
            collect_scalar_parameters(&twist.angle_radians, names);
        }
        if let Some(scale) = &self.scale {
            collect_scalar_parameters(&scale.end, names);
        }
        for section in &self.sections {
            collect_scalar_parameters(&section.position, names);
        }
    }
}
