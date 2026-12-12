//! Holes bored into a solid.

use super::*;
use std::collections::HashSet;

/// Removes a cylindrical bore from one solid. Position is length-valued,
/// axis is dimensionless; diameter and blind depth are positive lengths.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HoleOperation {
    pub input: String,
    pub position: VectorExpr,
    pub axis: VectorExpr,
    pub diameter: ScalarExpr,
    pub extent: HoleExtent,
    #[serde(default)]
    pub bottom: HoleBottom,
    #[serde(default)]
    pub finish: HoleFinish,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<Box<ThreadSpecification>>,
}

impl OperationDefinition for HoleOperation {
    fn dependencies(&self) -> Vec<&str> {
        let mut dependencies = vec![self.input.as_str()];
        if let HoleExtent::UpToFace { face } = &self.extent {
            face.dependencies(&mut dependencies);
        }
        dependencies
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.position, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.diameter, names);
        if let HoleBottom::DrillPoint { angle_radians } = &self.bottom {
            collect_scalar_parameters(angle_radians, names);
        }
        if let Some(thread) = &self.thread {
            collect_scalar_parameters(&thread.nominal_diameter, names);
            collect_scalar_parameters(&thread.pitch, names);
            if let Some(modeled) = &thread.modeled {
                for value in [&modeled.length, &modeled.runout].into_iter().flatten() {
                    collect_scalar_parameters(value, names);
                }
            }
        }
        match &self.extent {
            HoleExtent::Blind { depth } => collect_scalar_parameters(depth, names),
            HoleExtent::UpToFace { face } => collect_face_selector_parameters(face, names),
            _ => {}
        }
        match &self.finish {
            HoleFinish::Plain => {}
            HoleFinish::Counterbore {
                diameter,
                depth,
                relief,
            } => {
                collect_scalar_parameters(diameter, names);
                collect_scalar_parameters(depth, names);
                if let Some(relief) = relief {
                    collect_scalar_parameters(relief, names);
                }
            }
            HoleFinish::Countersink {
                diameter,
                angle_radians,
            } => {
                collect_scalar_parameters(diameter, names);
                collect_scalar_parameters(angle_radians, names);
            }
        }
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        if let HoleExtent::UpToFace { face } = &self.extent {
            face.names(names);
        }
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
