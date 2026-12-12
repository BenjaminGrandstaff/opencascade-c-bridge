//! Booleans and shape assembly: fuse, cut, common, compound, sew and solid.

use super::*;
use std::collections::HashSet;

/// The fields of a `fuse` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FuseOperation {
    pub left: String,
    pub right: String,
}

/// The fields of a `cut` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CutOperation {
    pub object: String,
    pub tool: String,
}

/// The fields of a `common` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CommonOperation {
    pub left: String,
    pub right: String,
}

/// Groups child shapes without fusing or sewing. Useful as a multi-tool
/// input to Cut. Children keep geometry and locations; overlaps remain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CompoundOperation {
    #[schemars(length(min = 1, max = 10000))]
    pub inputs: Vec<String>,
}

/// The fields of a `sew` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SewOperation {
    pub inputs: Vec<String>,
    pub tolerance: ScalarExpr,
}

/// The fields of a `make_solid` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MakeSolidOperation {
    pub shells: Vec<String>,
}

impl OperationDefinition for FuseOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.left, &self.right]
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}

    fn primary_input(&self) -> Option<&str> {
        Some(&self.left)
    }
}

impl OperationDefinition for CutOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.object, &self.tool]
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}

    fn primary_input(&self) -> Option<&str> {
        Some(&self.object)
    }
}

impl OperationDefinition for CommonOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.left, &self.right]
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}

    fn primary_input(&self) -> Option<&str> {
        Some(&self.left)
    }
}

impl OperationDefinition for CompoundOperation {
    fn dependencies(&self) -> Vec<&str> {
        self.inputs.iter().map(String::as_str).collect()
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}
}

impl OperationDefinition for SewOperation {
    fn dependencies(&self) -> Vec<&str> {
        self.inputs.iter().map(String::as_str).collect()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.tolerance, names);
    }
}

impl OperationDefinition for MakeSolidOperation {
    fn dependencies(&self) -> Vec<&str> {
        self.shells.iter().map(String::as_str).collect()
    }

    fn collect_parameters<'a>(&'a self, _names: &mut HashSet<&'a str>) {}
}
