//! Offsets, shells, thickened sheets and drafts.

use super::*;
use std::collections::HashSet;

/// Joined skin offset. Distance is a signed, nonzero length; tolerance is
/// a positive length. Uses native join semantics and retained ancestry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OffsetOperation {
    pub input: String,
    pub distance: ScalarExpr,
    pub tolerance: ScalarExpr,
}

/// The fields of a `hollow` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HollowOperation {
    pub input: String,
    pub faces: Vec<FaceSelector>,
    pub thickness: ScalarExpr,
    pub tolerance: ScalarExpr,
}

/// Thickens a sheet, the `input` faces or shells with no solids, into a
/// solid by the positive length `thickness` (schema 121). `side` grows it
/// along the face normals (`normal`, the default), against them
/// (`reverse`) or half to each side (`symmetric`). Sharp edges between
/// faces are mitred. Sheet faces generate their offset faces and free
/// edges their side walls. At most 10,000 sheet faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ThickenOperation {
    pub input: String,
    pub thickness: ScalarExpr,
    #[serde(default)]
    pub side: ThickenSide,
}

/// The fields of a `draft` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DraftOperation {
    pub input: String,
    pub faces: Vec<FaceSelector>,
    pub neutral_origin: VectorExpr,
    pub neutral_normal: VectorExpr,
    pub pull_direction: VectorExpr,
    pub angle_radians: ScalarExpr,
}

impl OperationDefinition for OffsetOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.distance, names);
        collect_scalar_parameters(&self.tolerance, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for HollowOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_faces(&self.input, &self.faces)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.faces {
            collect_face_selector_parameters(selector, names);
        }
        collect_scalar_parameters(&self.thickness, names);
        collect_scalar_parameters(&self.tolerance, names);
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        face_names(&self.faces, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for ThickenOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.thickness, names);
    }
}

impl OperationDefinition for DraftOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_faces(&self.input, &self.faces)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.faces {
            collect_face_selector_parameters(selector, names);
        }
        collect_vector_parameters(&self.neutral_origin, names);
        collect_vector_parameters(&self.neutral_normal, names);
        collect_vector_parameters(&self.pull_direction, names);
        collect_scalar_parameters(&self.angle_radians, names);
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        face_names(&self.faces, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
