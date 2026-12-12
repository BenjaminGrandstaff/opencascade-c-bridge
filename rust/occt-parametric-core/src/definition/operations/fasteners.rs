//! Catalog hardware, fastened joints and the holes they need.

use super::*;
use std::collections::HashSet;

fn joint_washers() -> bool {
    true
}

/// A catalog part from `occb_standard_parts_v1` (schema 180) at its
/// nominal dimensions: `nominal_diameter` picks the size (an M size, or a
/// dowel diameter), and screws and dowel pins need a positive `length`
/// (under the head for screws). `origin` is the seat: the underside of a
/// screw head, or the bearing face of a nut, washer or pin end; the part
/// extends along the dimensionless `axis`, with a screw head behind it.
/// Threads are not modeled: shanks and bores are plain at the nominal
/// diameter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StandardPartOperation {
    pub part: crate::standard_parts::StandardPartKind,
    pub nominal_diameter: ScalarExpr,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<ScalarExpr>,
    pub origin: VectorExpr,
    pub axis: VectorExpr,
}

/// Socket head cap screws (ISO 4762) through a stack of parts (schema
/// 186), held by nuts or a tapped last part: the hardware at every
/// position, as one compound. `stack` lists the parts' feature ids from
/// the head side; they must touch along each screw's axis line, which
/// passes through a `positions` entry along `axis` (toward the nut). The
/// screw length is the shortest standard length that fits unless
/// `length` is given. Drill the parts with `joint_holes`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FastenedJointOperation {
    #[schemars(length(min = 1, max = 8))]
    pub stack: Vec<String>,
    #[schemars(length(min = 1, max = 1000))]
    pub positions: Vec<VectorExpr>,
    pub axis: VectorExpr,
    pub nominal_diameter: ScalarExpr,
    #[serde(default)]
    pub fastening: crate::fasteners::JointFastening,
    #[serde(default)]
    pub head: crate::fasteners::JointHead,
    /// Plain washers (ISO 7089) under the head and the nut.
    #[serde(default = "joint_washers")]
    pub washers: bool,
    /// Clearance-hole series (ISO 273), medium when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<crate::hole_sizes::ClearanceSeries>,
    /// Screw length under the head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<ScalarExpr>,
    /// Least thread engagement in a tapped part; 1.5 diameters when
    /// omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engagement: Option<ScalarExpr>,
}

/// The holes a `fastened_joint` needs in one of its stack parts (schema
/// 186): clearance holes (with the head's counterbore in the first part)
/// or, in a tapped joint's last part, blind tap-drill holes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct JointHolesOperation {
    pub joint: String,
    pub input: String,
}

impl OperationDefinition for StandardPartOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.nominal_diameter, names);
        if let Some(length) = &self.length {
            collect_scalar_parameters(length, names);
        }
    }
}

impl OperationDefinition for FastenedJointOperation {
    fn dependencies(&self) -> Vec<&str> {
        self.stack.iter().map(String::as_str).collect()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for position in &self.positions {
            collect_vector_parameters(position, names);
        }
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.nominal_diameter, names);
        for value in self.length.iter().chain(&self.engagement) {
            collect_scalar_parameters(value, names);
        }
    }

    /// New hardware: the stack only places it.
    fn topology_inputs(&self) -> Vec<&str> {
        Vec::new()
    }
}

impl OperationDefinition for JointHolesOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.joint, &self.input]
    }

    /// None: holes follow their joint, which rebuilds them when it changes.
    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }
}
