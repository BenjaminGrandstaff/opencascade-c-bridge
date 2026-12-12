//! Profiles extruded or revolved into solids.

use super::*;
use std::collections::HashSet;

/// Sweeps a planar face or closed planar wire by a length-valued vector.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExtrudeOperation {
    pub input: String,
    pub direction: VectorExpr,
    #[serde(default)]
    pub extent: ExtrudeExtent,
}

/// Revolves a planar face or closed planar wire about a local axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RevolveOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub angle_radians: ScalarExpr,
    #[serde(default)]
    pub extent: RevolveExtent,
}

impl OperationDefinition for ExtrudeOperation {
    fn dependencies(&self) -> Vec<&str> {
        let mut dependencies = vec![self.input.as_str()];
        match &self.extent {
            ExtrudeExtent::UpToFace { target, face } => {
                dependencies.push(target);
                face.dependencies(&mut dependencies);
            }
            ExtrudeExtent::UpToNext { target } => dependencies.push(target),
            _ => {}
        }
        dependencies
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.direction, names);
        if let ExtrudeExtent::UpToFace { face, .. } = &self.extent {
            collect_face_selector_parameters(face, names);
        }
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        if let ExtrudeExtent::UpToFace { face, .. } = &self.extent {
            face.names(names);
        }
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }
}

impl OperationDefinition for RevolveOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.angle_radians, names);
    }
}
