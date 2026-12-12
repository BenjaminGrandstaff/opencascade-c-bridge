//! Sketches built into faces and wires.

use super::*;
use std::collections::HashSet;

/// The fields of a `sketch_face` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SketchFaceOperation {
    pub sketch: Box<SketchDefinition>,
}

/// The fields of a `sketch_wire` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SketchWireOperation {
    pub sketch: Box<SketchDefinition>,
}

/// The fields of a `sketch_open_wire` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SketchOpenWireOperation {
    pub sketch: Box<SketchDefinition>,
}

/// What every sketch operation shares: its sketch's face support and
/// projections are build dependencies, and named references, but no
/// topology flows from them into the sketch's output.
fn sketch_dependencies(sketch: &SketchDefinition) -> Vec<&str> {
    let mut inputs = Vec::new();
    if let Some(support) = &sketch.face_support {
        inputs.push(support.input.as_str());
        support.face.dependencies(&mut inputs);
    }
    for projection in &sketch.projections {
        inputs.push(projection.input.as_str());
        projection.edge.dependencies(&mut inputs);
    }
    inputs
}

fn sketch_reference_names<'a>(
    sketch: &'a SketchDefinition,
    names: &mut Vec<(&'a str, ReferenceUse)>,
) {
    if let Some(support) = &sketch.face_support {
        support.face.names(names);
    }
    for projection in &sketch.projections {
        projection.edge.names(names);
    }
}

macro_rules! sketch_operation {
    ($operation:ty) => {
        impl OperationDefinition for $operation {
            fn dependencies(&self) -> Vec<&str> {
                sketch_dependencies(&self.sketch)
            }

            fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
                self.sketch.collect_parameters(names);
            }

            fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
                sketch_reference_names(&self.sketch, names);
            }

            fn topology_inputs(&self) -> Vec<&str> {
                Vec::new()
            }
        }
    };
}

sketch_operation!(SketchFaceOperation);
sketch_operation!(SketchWireOperation);
sketch_operation!(SketchOpenWireOperation);
