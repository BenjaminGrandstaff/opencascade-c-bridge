//! Sheet metal parts and their flat blanks.

use super::*;
use std::collections::HashSet;

/// Constant-width sheet with tangent-length flanges and circular bends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SheetMetalOperation {
    pub definition: Box<SheetMetalDefinition>,
}

/// Flat blank linked to a directly named SheetMetal feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SheetMetalFlatOperation {
    pub input: String,
    pub neutral_factor: ScalarExpr,
    /// Bend allowances from a shop's table instead of the neutral factor
    /// (schema 161).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend_table: Option<Box<crate::sheet_metal::BendTable>>,
}

impl OperationDefinition for SheetMetalOperation {
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        self.definition.collect_parameters(names);
    }
}

impl OperationDefinition for SheetMetalFlatOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.neutral_factor, names);
    }
}
