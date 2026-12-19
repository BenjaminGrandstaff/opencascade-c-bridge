//! One struct per feature operation, grouped by family, each with what it
//! says about itself apart from geometry.
//!
//! [`FeatureOperation`] wraps these structs. To add an operation: write its
//! struct and its [`OperationDefinition`] in a family module here, add a
//! variant to [`FeatureOperation`] and a line to [`with_feature_operation!`],
//! and implement the kernel crate's `ExecuteOperation` for it.

use super::*;
use std::collections::HashSet;

mod body_edits;
mod booleans;
mod direct_edit;
mod edge_treatments;
mod extrusions;
mod fasteners;
mod holes;
mod lofts;
mod patterns;
mod primitives;
mod regions;
mod ribs;
mod sheet_metal;
mod shells;
mod sketches;
mod sweeps;
mod threads;
mod transforms;

pub use body_edits::*;
pub use booleans::*;
pub use direct_edit::*;
pub use edge_treatments::*;
pub use extrusions::*;
pub use fasteners::*;
pub use holes::*;
pub use lofts::*;
pub use patterns::*;
pub use primitives::*;
pub use regions::*;
pub use ribs::*;
pub use sheet_metal::*;
pub use shells::*;
pub use sketches::*;
pub use sweeps::*;
pub use threads::*;
pub use transforms::*;

/// What a feature operation says about itself without the geometry kernel:
/// the outputs and parameters it reads, the named references its selectors
/// use, and the body it modifies.
///
/// Every operation must state its dependencies and parameters; the rest
/// have defaults that suit an operation making a new body from its inputs.
pub trait OperationDefinition {
    /// Direct output dependencies, including embedded selectors. Use
    /// `FamilyDefinition::feature_inputs` to expand named references.
    fn dependencies(&self) -> Vec<&str>;

    /// Adds the names of the parameters its expressions and selectors read.
    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>);

    /// Adds the named references its selectors use. None by default.
    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        let _ = names;
    }

    /// Inputs whose topology contributes to its output: by default all its
    /// dependencies. Selector targets, face support and projection sources
    /// are build dependencies only.
    fn topology_inputs(&self) -> Vec<&str> {
        self.dependencies()
    }

    /// The body a modifier works on, which a suppressed modifier passes
    /// through; `None`, the default, for operations that make a new body.
    fn primary_input(&self) -> Option<&str> {
        None
    }
}

/// Evaluates `$body` with `$op` bound to the operation struct inside a
/// [`FeatureOperation`] (by reference when given a reference). The one match
/// over every operation: callers dispatch through it to the struct's
/// [`OperationDefinition`] or the kernel's `ExecuteOperation`.
#[macro_export]
macro_rules! with_feature_operation {
    ($operation:expr, $op:ident => $body:expr) => {
        match $operation {
            $crate::FeatureOperation::SheetMetal($op) => $body,
            $crate::FeatureOperation::SheetMetalFlat($op) => $body,
            $crate::FeatureOperation::Box($op) => $body,
            $crate::FeatureOperation::Sweep($op) => $body,
            $crate::FeatureOperation::Loft($op) => $body,
            $crate::FeatureOperation::ProfileLoft($op) => $body,
            $crate::FeatureOperation::Cylinder($op) => $body,
            $crate::FeatureOperation::StandardPart($op) => $body,
            $crate::FeatureOperation::FastenedJoint($op) => $body,
            $crate::FeatureOperation::JointHoles($op) => $body,
            $crate::FeatureOperation::Cone($op) => $body,
            $crate::FeatureOperation::Sphere($op) => $body,
            $crate::FeatureOperation::SketchFace($op) => $body,
            $crate::FeatureOperation::SketchWire($op) => $body,
            $crate::FeatureOperation::SketchOpenWire($op) => $body,
            $crate::FeatureOperation::PlanarRegion($op) => $body,
            $crate::FeatureOperation::Extrude($op) => $body,
            $crate::FeatureOperation::Rib($op) => $body,
            $crate::FeatureOperation::Revolve($op) => $body,
            $crate::FeatureOperation::Translate($op) => $body,
            $crate::FeatureOperation::Mirror($op) => $body,
            $crate::FeatureOperation::Scale($op) => $body,
            $crate::FeatureOperation::Rotate($op) => $body,
            $crate::FeatureOperation::Thread($op) => $body,
            $crate::FeatureOperation::Helix($op) => $body,
            $crate::FeatureOperation::Fuse($op) => $body,
            $crate::FeatureOperation::Cut($op) => $body,
            $crate::FeatureOperation::Hole($op) => $body,
            $crate::FeatureOperation::Common($op) => $body,
            $crate::FeatureOperation::CircularPattern($op) => $body,
            $crate::FeatureOperation::LinearPattern($op) => $body,
            $crate::FeatureOperation::CurvePattern($op) => $body,
            $crate::FeatureOperation::FillPattern($op) => $body,
            $crate::FeatureOperation::TablePattern($op) => $body,
            $crate::FeatureOperation::Compound($op) => $body,
            $crate::FeatureOperation::Sew($op) => $body,
            $crate::FeatureOperation::MakeSolid($op) => $body,
            $crate::FeatureOperation::Fillet($op) => $body,
            $crate::FeatureOperation::VariableFillet($op) => $body,
            $crate::FeatureOperation::Chamfer($op) => $body,
            $crate::FeatureOperation::Unify($op) => $body,
            $crate::FeatureOperation::Split($op) => $body,
            $crate::FeatureOperation::Thicken($op) => $body,
            $crate::FeatureOperation::Offset($op) => $body,
            $crate::FeatureOperation::Hollow($op) => $body,
            $crate::FeatureOperation::Draft($op) => $body,
            $crate::FeatureOperation::RemoveFaces($op) => $body,
            $crate::FeatureOperation::OffsetFaces($op) => $body,
            $crate::FeatureOperation::MoveFaces($op) => $body,
            $crate::FeatureOperation::StepSolid($op) => $body,
            $crate::FeatureOperation::ReplacePlanarFace($op) => $body,
        }
    };
}

/// `input`, then each face selector's own dependencies.
fn input_and_faces<'a>(input: &'a str, faces: &'a [FaceSelector]) -> Vec<&'a str> {
    let mut dependencies = vec![input];
    for selector in faces {
        selector.dependencies(&mut dependencies);
    }
    dependencies
}

/// `input`, then each edge selector's own dependencies.
fn input_and_edges<'a>(input: &'a str, edges: &'a [EdgeSelector]) -> Vec<&'a str> {
    let mut dependencies = vec![input];
    for selector in edges {
        selector.dependencies(&mut dependencies);
    }
    dependencies
}

fn face_names<'a>(faces: &'a [FaceSelector], names: &mut Vec<(&'a str, ReferenceUse)>) {
    for selector in faces {
        selector.names(names);
    }
}

fn edge_names<'a>(edges: &'a [EdgeSelector], names: &mut Vec<(&'a str, ReferenceUse)>) {
    for selector in edges {
        selector.names(names);
    }
}
