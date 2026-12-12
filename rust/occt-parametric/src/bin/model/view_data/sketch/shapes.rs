//! Authored shapes (rectangles, slots, conics, polygons) and driven
//! reference dimensions.

use super::*;

/// One group per authored shape. `shapes` are the sketch's own, before
/// pattern copies are expanded.
pub(super) fn push_shapes(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    shapes: &[SketchShape],
) -> Result<(), Failure> {
    for shape in shapes {
        let (label, anchor, expression) = match shape {
            SketchShape::Rectangle {
                first,
                opposite,
                angle,
                ..
            } => (
                if angle.is_some() {
                    "rotated rectangle".to_owned()
                } else {
                    "rectangle".to_owned()
                },
                vec![ix.point(first), ix.point(opposite)],
                json!(angle),
            ),
            SketchShape::Slot {
                start, end, radius, ..
            } => (
                format!(
                    "slot R {} mm",
                    length_label(radius.evaluate(ix.parameters).stage("sketch")?.value)
                ),
                vec![ix.point(start), ix.point(end)],
                json!(radius),
            ),
            SketchShape::Conic {
                start,
                control,
                end,
                rho,
                ..
            } => {
                let value = match rho {
                    Some(rho) => rho.evaluate(ix.parameters).stage("sketch")?.value,
                    None => 0.5,
                };
                let kind = if (value - 0.5).abs() <= 1e-12 {
                    "parabola"
                } else if value < 0.5 {
                    "elliptic"
                } else {
                    "hyperbolic"
                };
                (
                    format!("conic ρ {value:.3} ({kind})"),
                    vec![ix.point(start), ix.point(control), ix.point(end)],
                    json!(rho),
                )
            }
            SketchShape::Polygon { center, sides, .. } => (
                format!("regular {sides}-gon"),
                vec![ix.point(center)],
                json!(null),
            ),
        };
        annotations.push(
            Annotation {
                id: format!("shape-{}", shape.id()),
                label,
                kind: AnnotationKind::Group,
                status: AnnotationStatus::Constructed,
                targets: shape.boundary(),
                parameters: names(&expression),
                anchors: json!(anchor),
                detail: json!({"shape": shape, "boundary": shape.boundary()}),
            }
            .into(),
        );
    }
    Ok(())
}

/// Driven (reference) dimensions: measured on the solved sketch, never
/// constraining it.
pub(super) fn push_measurements(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
) -> Result<(), Failure> {
    let sketch = ix.sketch;
    for ((id, value), measurement) in sketch
        .measure(ix.parameters, ix.solution)
        .stage("sketch")?
        .into_iter()
        .zip(&sketch.measurements)
    {
        let (targets, anchor_ids): (Vec<&str>, Vec<String>) = match &measurement.measure {
            SketchMeasure::Distance { first, second }
            | SketchMeasure::HorizontalDistance { first, second }
            | SketchMeasure::VerticalDistance { first, second } => {
                (vec![first, second], vec![first.clone(), second.clone()])
            }
            SketchMeasure::PointLineDistance { point, line } => {
                (vec![point, line], vec![point.clone()])
            }
            SketchMeasure::Angle { first, second } => (vec![first, second], vec![]),
            SketchMeasure::LineAngle { line } => (vec![line], vec![]),
            SketchMeasure::ArcAngle { arc: curve }
            | SketchMeasure::Radius { curve }
            | SketchMeasure::Diameter { curve }
            | SketchMeasure::CurveLength { curve } => {
                (vec![curve], ix.curve_anchor(curve).into_iter().collect())
            }
        };
        let anchors = if anchor_ids.is_empty() {
            targets
                .iter()
                .filter_map(|id| ix.lines.get(id))
                .map(|l| ix.line_midpoint(l))
                .collect::<Vec<_>>()
        } else {
            anchor_ids.iter().map(|id| ix.point(id)).collect()
        };
        let unit = if measurement.measure.is_angle() {
            "rad"
        } else {
            "mm"
        };
        annotations.push(
            Annotation {
                id: format!("measurement-{id}"),
                label: format!("({} {unit})", length_label(value)),
                kind: AnnotationKind::Dimension,
                status: AnnotationStatus::Measured,
                targets: targets.into_iter().map(str::to_owned).collect(),
                parameters: vec![],
                anchors: json!(anchors),
                detail: json!({
                    "measurement": measurement,
                    "value": value,
                    "unit": unit,
                    "driving": false,
                    "description": "Reference dimension measured on the solved sketch; \
                        it does not constrain geometry.",
                }),
            }
            .into(),
        );
    }
    Ok(())
}
