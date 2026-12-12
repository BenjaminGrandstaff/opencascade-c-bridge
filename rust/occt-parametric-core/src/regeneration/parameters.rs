//! Collection of the parameters each feature operation, selector, and expression reads.

use super::*;

/// Adds the parameters `operation` reads; see [`OperationDefinition::collect_parameters`].
pub fn collect_operation_parameters<'a>(
    operation: &'a FeatureOperation,
    names: &mut HashSet<&'a str>,
) {
    crate::with_feature_operation!(operation, op => op.collect_parameters(names));
}

pub fn collect_scalar_parameters<'a>(expression: &'a ScalarExpr, names: &mut HashSet<&'a str>) {
    match expression {
        ScalarExpr::Parameter(name) => {
            names.insert(name);
        }
        ScalarExpr::CarrLaneTapDrillV1 {
            nominal_diameter,
            pitch,
            ..
        } => {
            collect_scalar_parameters(nominal_diameter, names);
            collect_scalar_parameters(pitch, names);
        }
        ScalarExpr::Negate(value)
        | ScalarExpr::Absolute(value)
        | ScalarExpr::SquareRoot(value)
        | ScalarExpr::Sine(value)
        | ScalarExpr::Cosine(value)
        | ScalarExpr::Tangent(value)
        | ScalarExpr::ArcSine(value)
        | ScalarExpr::ArcCosine(value)
        | ScalarExpr::CarrLaneSocketHeadV1 {
            nominal_diameter: value,
            ..
        }
        | ScalarExpr::StandardPartDimensionV1 {
            nominal_diameter: value,
            ..
        }
        | ScalarExpr::Iso273ClearanceV1 {
            nominal_diameter: value,
            ..
        } => {
            collect_scalar_parameters(value, names);
        }
        ScalarExpr::Add(left, right)
        | ScalarExpr::Subtract(left, right)
        | ScalarExpr::Multiply(left, right)
        | ScalarExpr::Divide(left, right)
        | ScalarExpr::Minimum(left, right)
        | ScalarExpr::Maximum(left, right)
        | ScalarExpr::Hypotenuse(left, right)
        | ScalarExpr::Power {
            base: left,
            exponent: right,
        }
        | ScalarExpr::ArcTangent2 { y: left, x: right }
        | ScalarExpr::RoundToStep {
            value: left,
            step: right,
            ..
        } => {
            collect_scalar_parameters(left, names);
            collect_scalar_parameters(right, names);
        }
        ScalarExpr::Interpolate { from, to, fraction } => {
            collect_scalar_parameters(from, names);
            collect_scalar_parameters(to, names);
            collect_scalar_parameters(fraction, names);
        }
        ScalarExpr::VectorLength(value) => collect_vector_parameters(value, names),
        ScalarExpr::DotProduct(left, right) => {
            collect_vector_parameters(left, names);
            collect_vector_parameters(right, names);
        }
        ScalarExpr::Clamp {
            value,
            minimum,
            maximum,
        } => {
            collect_scalar_parameters(value, names);
            collect_scalar_parameters(minimum, names);
            collect_scalar_parameters(maximum, names);
        }
        ScalarExpr::Conditional {
            left,
            right,
            when_true,
            when_false,
            ..
        } => {
            collect_scalar_parameters(left, names);
            collect_scalar_parameters(right, names);
            collect_scalar_parameters(when_true, names);
            collect_scalar_parameters(when_false, names);
        }
        ScalarExpr::Literal(_) | ScalarExpr::MaterialPropertyV1 { .. } => {}
    }
}

pub fn collect_vector_parameters<'a>(expression: &'a VectorExpr, names: &mut HashSet<&'a str>) {
    match expression {
        VectorExpr::Parameter(name) => {
            names.insert(name);
        }
        VectorExpr::Components { x, y, z } => {
            collect_scalar_parameters(x, names);
            collect_scalar_parameters(y, names);
            collect_scalar_parameters(z, names);
        }
        VectorExpr::Add(left, right) | VectorExpr::Subtract(left, right) => {
            collect_vector_parameters(left, names);
            collect_vector_parameters(right, names);
        }
        VectorExpr::Scale { vector, factor } => {
            collect_vector_parameters(vector, names);
            collect_scalar_parameters(factor, names);
        }
        VectorExpr::Normalize(vector) => collect_vector_parameters(vector, names),
        VectorExpr::Literal(_) => {}
    }
}

pub fn collect_edge_selector_parameters<'a>(
    selector: &'a EdgeSelector,
    names: &mut HashSet<&'a str>,
) {
    match selector {
        EdgeSelector::NearestCenter {
            target,
            maximum_distance,
        } => {
            collect_vector_parameters(target, names);
            collect_scalar_parameters(maximum_distance, names);
        }
        EdgeSelector::AtExtreme { tolerance, .. } => {
            collect_scalar_parameters(tolerance, names);
        }
        EdgeSelector::Longest {
            relative_tolerance, ..
        } => collect_scalar_parameters(relative_tolerance, names),
        EdgeSelector::CircularRadius { minimum, maximum }
        | EdgeSelector::CurvatureRadius { minimum, maximum }
        | EdgeSelector::CurvatureRadiusRange {
            minimum, maximum, ..
        } => {
            collect_scalar_parameters(minimum, names);
            collect_scalar_parameters(maximum, names);
        }
        EdgeSelector::CurvatureRadiusBounds {
            minimum,
            maximum,
            relative_tolerance,
            ..
        } => {
            collect_scalar_parameters(minimum, names);
            collect_scalar_parameters(maximum, names);
            collect_scalar_parameters(relative_tolerance, names);
        }
        EdgeSelector::Union(selectors) | EdgeSelector::Intersection(selectors) => {
            for selector in selectors {
                collect_edge_selector_parameters(selector, names);
            }
        }
        EdgeSelector::Difference { base, subtract } => {
            collect_edge_selector_parameters(base, names);
            collect_edge_selector_parameters(subtract, names);
        }
        EdgeSelector::History { source, .. } => collect_edge_selector_parameters(source, names),
        EdgeSelector::Persistent { select, .. } => collect_edge_selector_parameters(select, names),
        // A named reference's parameters join its users' signatures directly.
        EdgeSelector::Named(_) | EdgeSelector::SketchCurve { .. } => {}
    }
}

pub fn collect_face_selector_parameters<'a>(
    selector: &'a FaceSelector,
    names: &mut HashSet<&'a str>,
) {
    match selector {
        FaceSelector::NearestCenter {
            target,
            maximum_distance,
        } => {
            collect_vector_parameters(target, names);
            collect_scalar_parameters(maximum_distance, names);
        }
        FaceSelector::AtExtreme { tolerance, .. } => {
            collect_scalar_parameters(tolerance, names);
        }
        FaceSelector::NormalAligned {
            direction,
            minimum_dot,
        } => {
            collect_vector_parameters(direction, names);
            collect_scalar_parameters(minimum_dot, names);
        }
        FaceSelector::LargestArea {
            relative_tolerance, ..
        } => collect_scalar_parameters(relative_tolerance, names),
        FaceSelector::AdjacentToEdges { edges, .. } => {
            collect_edge_selector_parameters(edges, names);
        }
        FaceSelector::TangentTo {
            faces,
            angular_tolerance,
            ..
        } => {
            collect_face_selector_parameters(faces, names);
            if let Some(tolerance) = angular_tolerance {
                collect_scalar_parameters(tolerance, names);
            }
        }
        FaceSelector::Union(selectors) | FaceSelector::Intersection(selectors) => {
            for selector in selectors {
                collect_face_selector_parameters(selector, names);
            }
        }
        FaceSelector::Difference { base, subtract } => {
            collect_face_selector_parameters(base, names);
            collect_face_selector_parameters(subtract, names);
        }
        FaceSelector::History { source, .. } => collect_face_selector_parameters(source, names),
        FaceSelector::Persistent { select, .. } => collect_face_selector_parameters(select, names),
        FaceSelector::Named(_) | FaceSelector::SketchRegion { .. } => {}
        FaceSelector::GeneratedFromEdges { source, .. } => {
            collect_edge_selector_parameters(source, names)
        }
    }
}

pub fn collect_loft_parameters<'a>(sections: &'a [LoftSection], names: &mut HashSet<&'a str>) {
    for section in sections {
        for vector in [&section.origin, &section.x_axis, &section.y_axis] {
            collect_vector_parameters(vector, names);
        }
        collect_scalar_parameters(&section.scale, names);
        if let Some(angle) = &section.rotation_radians {
            collect_scalar_parameters(angle, names);
        }
    }
}
