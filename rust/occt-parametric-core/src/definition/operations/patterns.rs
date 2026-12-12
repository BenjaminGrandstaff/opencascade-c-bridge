//! Copies of a feature: circular, linear, along a curve, filling a region, or at listed offsets.

use super::*;
use std::collections::HashSet;

/// Rotates copies by i*angle_step_radians, including the seed. Count is
/// an integer-valued scalar; origin is length-valued and axis scalar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CircularPatternOperation {
    pub input: String,
    pub origin: VectorExpr,
    pub axis: VectorExpr,
    pub count: ScalarExpr,
    pub angle_step_radians: ScalarExpr,
    /// Copy indices to leave out (schema 184); 0 is the seed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 10000))]
    pub skip: Vec<usize>,
}

/// Repeats the input at i*step, including i=0, into an unfused compound.
/// Step is a length vector. Count is an integer-valued scalar in 1..=10000.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LinearPatternOperation {
    pub input: String,
    pub step: VectorExpr,
    pub count: ScalarExpr,
    /// Copy indices to leave out (schema 184); 0 is the seed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 10000))]
    pub skip: Vec<usize>,
}

/// Copies spaced evenly by arc length along `path` (schema 184), a
/// feature whose output is one edge or wire, such as a sketch open wire.
/// The input is modeled at the path's start; copy i moves to the point
/// i/(count-1) of the way along an open path, or i/count around a closed
/// one. With `tangent` orientation each copy also turns with the path,
/// carried along it without twist; `fixed` copies only move. Count is in
/// 1..=10000; `skip` leaves out copy indices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CurvePatternOperation {
    pub input: String,
    pub path: String,
    pub count: ScalarExpr,
    #[serde(default)]
    pub orientation: CurvePatternOrientation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 10000))]
    pub skip: Vec<usize>,
}

/// Copies at the sites of a grid that lie inside a planar region
/// (schema 184): the face of `region` (its only face, or the one `face`
/// selects). The grid passes through `anchor` projected onto the face's
/// plane, the point of the input that marks its site; its rows run along
/// `direction` (projected into the plane) every `spacing`, and rows are
/// `row_spacing` apart. `staggered` shifts every other row by half a
/// spacing. A site is kept when it lies inside the face at least
/// `margin` from its boundary, holes included. At most 10,000 sites.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FillPatternOperation {
    pub input: String,
    pub region: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<FaceSelector>,
    pub anchor: VectorExpr,
    pub direction: VectorExpr,
    pub spacing: ScalarExpr,
    pub row_spacing: ScalarExpr,
    #[serde(default)]
    pub layout: FillPatternLayout,
    pub margin: ScalarExpr,
}

/// Copies moved by each listed offset (schema 184), for uneven spacing.
/// Include a zero offset to keep the input's own place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TablePatternOperation {
    pub input: String,
    #[schemars(length(min = 1, max = 10000))]
    pub offsets: Vec<VectorExpr>,
}

impl OperationDefinition for CircularPatternOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.origin, names);
        collect_vector_parameters(&self.axis, names);
        collect_scalar_parameters(&self.count, names);
        collect_scalar_parameters(&self.angle_step_radians, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for LinearPatternOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_vector_parameters(&self.step, names);
        collect_scalar_parameters(&self.count, names);
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for CurvePatternOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input, &self.path]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        collect_scalar_parameters(&self.count, names);
    }

    fn topology_inputs(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}

impl OperationDefinition for FillPatternOperation {
    fn dependencies(&self) -> Vec<&str> {
        let mut dependencies = vec![self.input.as_str(), self.region.as_str()];
        if let Some(face) = &self.face {
            face.dependencies(&mut dependencies);
        }
        dependencies
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        if let Some(face) = &self.face {
            collect_face_selector_parameters(face, names);
        }
        collect_vector_parameters(&self.anchor, names);
        collect_vector_parameters(&self.direction, names);
        collect_scalar_parameters(&self.spacing, names);
        collect_scalar_parameters(&self.row_spacing, names);
        collect_scalar_parameters(&self.margin, names);
    }

    fn reference_names<'a>(&'a self, names: &mut Vec<(&'a str, ReferenceUse)>) {
        if let Some(face) = &self.face {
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

impl OperationDefinition for TablePatternOperation {
    fn dependencies(&self) -> Vec<&str> {
        vec![&self.input]
    }

    fn collect_parameters<'a>(&'a self, names: &mut HashSet<&'a str>) {
        for offset in &self.offsets {
            collect_vector_parameters(offset, names);
        }
    }

    fn primary_input(&self) -> Option<&str> {
        Some(&self.input)
    }
}
