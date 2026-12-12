//! Fillets and chamfers on selected edges.

use super::*;
use std::collections::HashSet;

/// The fields of a `fillet` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FilletOperation {
    pub input: String,
    pub edges: Vec<EdgeSelector>,
    pub radius: ScalarExpr,
}

/// Radius evolution over open tangent contours. With no interior stations,
/// the law is linear. Otherwise OCCT smoothly interpolates the samples.
/// Positive length-valued radii and dimensionless station positions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct VariableFilletOperation {
    pub input: String,
    pub edges: Vec<EdgeSelector>,
    pub start_radius: ScalarExpr,
    pub end_radius: ScalarExpr,
    #[serde(default)]
    pub stations: Vec<FilletRadiusStation>,
    #[serde(default)]
    pub spine_direction: FilletSpineDirection,
}

/// The fields of a `chamfer` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ChamferOperation {
    pub input: String,
    pub edges: Vec<EdgeSelector>,
    pub distance: ScalarExpr,
}

impl OperationDefinition for FilletOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_edges(&self.input, &self.edges)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.edges {
            collect_edge_selector_parameters(selector, names);
        }
        collect_scalar_parameters(&self.radius, names);
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        edge_names(&self.edges, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for VariableFilletOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_edges(&self.input, &self.edges)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.edges {
            collect_edge_selector_parameters(selector, names);
        }
        collect_scalar_parameters(&self.start_radius, names);
        collect_scalar_parameters(&self.end_radius, names);
        for station in &self.stations {
            collect_scalar_parameters(&station.position, names);
            collect_scalar_parameters(&station.radius, names);
        }
        if let FilletSpineDirection::FromPoint { point } = &self.spine_direction {
            collect_vector_parameters(point, names);
        }
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        edge_names(&self.edges, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for ChamferOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_edges(&self.input, &self.edges)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.edges {
            collect_edge_selector_parameters(selector, names);
        }
        collect_scalar_parameters(&self.distance, names);
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        edge_names(&self.edges, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
