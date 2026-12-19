//! Feature execution against the kernel.
//!
//! Each operation struct builds its own shape through [`ExecuteOperation`],
//! implemented in the kernel module for its family: `primitives`, `holes`,
//! `booleans` and so on, beside the helpers it uses.

use super::*;

mod body_edits;
mod booleans;
mod direct_edit;
mod edge_treatments;
mod extrusions;
mod fasteners;
mod sheet_metal;
mod shells;
mod sketches;
mod transforms;
pub(crate) use fasteners::joint_threads;
pub use fasteners::{PartInstanceFasteners, PlacedJoint, joint_hole_callouts};
mod holes;
pub use holes::PartInstanceHoles;
mod hollow;
mod loft;
pub use loft::{
    LoftProfileCheck, LoftProfileIssue, LoftProfileReport, LoftStationRegionCheck,
    ResolvedLoftEndTangent, ResolvedLoftProfileSeam, diagnose_loft_profiles,
};
mod patterns;
mod primitives;
mod regions;
mod ribs;
pub(crate) mod sketch_projection;
pub use sketch_projection::PartInstanceProjection;
pub(crate) mod sketch_support;
pub use sketch_support::{PartInstanceSupport, geometry_datums};
mod split;
mod sweeps;
mod thicken;
pub(crate) mod threads;
mod variable_fillet;

/// What an operation reads while it builds: the session, the family's
/// datums and features, the feature being built, its parameter values, and
/// the shapes already built.
#[derive(Clone, Copy)]
pub(crate) struct Execution<'a, 'session> {
    pub(crate) session: &'session Session,
    pub(crate) datums: &'a HashMap<&'a str, &'a DatumDefinition>,
    pub(crate) definitions: &'a Features<'a>,
    pub(crate) feature: &'a FeatureDefinition,
    pub(crate) parameters: &'a HashMap<String, ParameterValue>,
    pub(crate) shapes: &'a HashMap<String, Shape<'session>>,
}

/// Builds an operation's shape in the kernel. The kernel half of an
/// operation; its core half is `OperationDefinition`.
pub(crate) trait ExecuteOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError>;
}

pub(crate) fn execute_feature<'session>(
    session: &'session Session,
    datums: &HashMap<&str, &DatumDefinition>,
    definitions: &Features<'_>,
    feature: &FeatureDefinition,
    parameters: &HashMap<String, ParameterValue>,
    shapes: &HashMap<String, Shape<'session>>,
) -> Result<Shape<'session>, ModelError> {
    let execution = Execution {
        session,
        datums,
        definitions,
        feature,
        parameters,
        shapes,
    };
    occt_parametric_core::with_feature_operation!(&feature.operation, op => op.execute(&execution))
}

fn is_group(input: &str, definitions: &Features<'_>) -> bool {
    definitions.by_id.get(input).is_some_and(|f| {
        matches!(
            f.operation,
            FeatureOperation::Compound(CompoundOperation { .. })
                | FeatureOperation::LinearPattern(LinearPatternOperation { .. })
                | FeatureOperation::CircularPattern(CircularPatternOperation { .. })
                | FeatureOperation::CurvePattern(CurvePatternOperation { .. })
                | FeatureOperation::FillPattern(FillPatternOperation { .. })
                | FeatureOperation::TablePattern(TablePatternOperation { .. })
        )
    })
}
