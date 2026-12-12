//! Direct edits of selected faces (schema 183).

use super::*;
use std::collections::HashSet;

/// Direct edit (schema 183): deletes the selected faces of a solid and
/// closes the gap from the faces around them, so holes, pockets, bosses,
/// fillets and chamfers vanish as if never modeled. A selection the
/// kernel cannot remove completely is an error, never a partial edit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RemoveFacesOperation {
    pub input: String,
    #[schemars(length(min = 1))]
    pub faces: Vec<FaceSelector>,
}

/// Direct edit (schema 183): moves the selected faces along their
/// outward normals by `distance`, a signed nonzero length (positive adds
/// material; on a hole's wall it narrows the hole), and re-intersects
/// the faces around them, which keep their surfaces. `tolerance` is a
/// positive length. Faces keep their identity for later selectors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OffsetFacesOperation {
    pub input: String,
    #[schemars(length(min = 1))]
    pub faces: Vec<FaceSelector>,
    pub distance: ScalarExpr,
    pub tolerance: ScalarExpr,
}

/// Direct edit (schema 183): moves the material the selected faces bound
/// by `offset`, such as a hole, pocket, boss or rib. The faces are
/// removed, then the region they took away is cut, and the region they
/// added is fused, at the moved place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MoveFacesOperation {
    pub input: String,
    #[schemars(length(min = 1))]
    pub faces: Vec<FaceSelector>,
    pub offset: VectorExpr,
}

impl OperationDefinition for RemoveFacesOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_faces(&self.input, &self.faces)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.faces {
            collect_face_selector_parameters(selector, names);
        }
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

impl OperationDefinition for OffsetFacesOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_faces(&self.input, &self.faces)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.faces {
            collect_face_selector_parameters(selector, names);
        }
        collect_scalar_parameters(&self.distance, names);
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

impl OperationDefinition for MoveFacesOperation {
    fn dependencies(&self) -> Vec<&str> {
        input_and_faces(&self.input, &self.faces)
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for selector in &self.faces {
            collect_face_selector_parameters(selector, names);
        }
        collect_vector_parameters(&self.offset, names);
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
