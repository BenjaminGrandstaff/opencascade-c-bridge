//! The edited profile and the edits that derive it (region selection and
//! edits, curve splits and extensions, trims, fillets, chamfers, offsets),
//! then linked-copy patterns.

use super::*;

/// The profile after its edits, sampled as polylines, or why it could not
/// be built. A curve-edit failure is reported when the profile itself built.
pub(super) fn edited_profile(
    session: &Session,
    ix: &SceneIndex,
    closed: bool,
    curve_edit_error: Option<&String>,
) -> (Vec<Vec<Point>>, Option<String>) {
    match ix
        .sketch
        .preview_edited_profile(session, ix.parameters, ix.solution, 32, closed)
    {
        Ok(lines) => (
            lines
                .into_iter()
                .map(|line| line.into_iter().map(|p| [p.x, p.y, 0.0]).collect())
                .collect(),
            curve_edit_error.cloned(),
        ),
        Err(error) => (Vec::new(), Some(error.message)),
    }
}

/// Region, curve and profile edit annotations. Each is marked failed or
/// unverified when the edited profile could not be built.
pub(super) fn push_profile_edits(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    edited_profile: &[Vec<Point>],
    profile_error: Option<&String>,
) -> Result<(), Failure> {
    let sketch = ix.sketch;
    let built = if profile_error.is_none() {
        AnnotationStatus::Constructed
    } else {
        AnnotationStatus::Failed
    };
    if let Some(discovery) = &sketch.region_discovery {
        annotations.push(
            Annotation {
                id: "region-discovery".into(),
                label: if discovery.merge_adjacent {
                    "Composed material regions".into()
                } else if discovery.seeds.is_empty() {
                    "All bounded regions".into()
                } else {
                    "Selected regions".into()
                },
                kind: AnnotationKind::Group,
                status: built,
                targets: discovery.seeds.clone(),
                parameters: names(&json!(sketch.points)),
                anchors: json!(
                    discovery
                        .seeds
                        .iter()
                        .map(|id| ix.point(id))
                        .collect::<Vec<_>>()
                ),
                detail: json!({
                    "selection": discovery,
                    "native_boundary_edges": edited_profile.len(),
                    "error": profile_error,
                }),
            }
            .into(),
        );
    }
    for (i, edit) in sketch.region_edits.iter().enumerate() {
        annotations.push(
            Annotation {
                id: format!("region-edit-{i}"),
                label: format!("Region edits at {}", edit.seed),
                kind: AnnotationKind::Group,
                status: built,
                targets: vec![edit.seed.clone()],
                parameters: names(&json!(edit)),
                anchors: json!([ix.point(&edit.seed)]),
                detail: json!({"edit": edit, "error": profile_error}),
            }
            .into(),
        );
    }
    for (i, operation) in sketch.curve_operations.iter().enumerate() {
        annotations.push(
            Annotation {
                id: format!("curve-edit-{i}"),
                label: match operation {
                    SketchCurveOperation::Split {
                        entity,
                        before,
                        after,
                        ..
                    } => format!("Split {entity} → {before}, {after}"),
                    SketchCurveOperation::ExtendTo { entity, target, .. } => {
                        format!("Extend {entity} to {target}")
                    }
                },
                kind: AnnotationKind::Group,
                status: built,
                targets: vec![],
                parameters: names(&json!(operation)),
                anchors: json!([]),
                detail: json!(operation),
            }
            .into(),
        );
    }
    for (i, operation) in sketch.profile_operations.iter().enumerate() {
        annotations.push(profile_operation(ix, i, operation, profile_error)?);
    }
    Ok(())
}

fn profile_operation(
    ix: &SceneIndex,
    index: usize,
    operation: &SketchProfileOperation,
    profile_error: Option<&String>,
) -> Result<Value, Failure> {
    let length = |value: &ScalarExpr| -> Result<String, Failure> {
        Ok(length_label(
            value.evaluate(ix.parameters).stage("sketch")?.value,
        ))
    };
    let detail = serde_json::to_value(operation).stage("sketch")?;
    let mut control_names: BTreeSet<String> = names(&detail).into_iter().collect();
    let (label, targets) = match operation {
        SketchProfileOperation::Trim { entity, .. } => {
            (format!("Trim {entity}"), vec![entity.clone()])
        }
        SketchProfileOperation::TrimBetween { entity, from, to } => {
            let mut targets = vec![entity.clone()];
            for bound in [from, to] {
                match bound {
                    SketchTrimBound::Point { point } => targets.push(point.clone()),
                    SketchTrimBound::Crossing { curve, near } => {
                        targets.extend([curve.clone(), near.clone()])
                    }
                    _ => {}
                }
            }
            (format!("Trim {entity} between bounds"), targets)
        }
        SketchProfileOperation::Extend { entity, .. } => {
            (format!("Extend {entity}"), vec![entity.clone()])
        }
        SketchProfileOperation::Fillet { point, radius } => (
            format!("Fillet R {} mm", length(radius)?),
            vec![point.clone()],
        ),
        SketchProfileOperation::Chamfer {
            point,
            incoming,
            outgoing,
        } => (
            format!("Chamfer {} × {} mm", length(incoming)?, length(outgoing)?),
            vec![point.clone()],
        ),
        SketchProfileOperation::Offset { distance, .. } => {
            (format!("Offset {} mm", length(distance)?), vec![])
        }
    };
    // A fillet or chamfer sits at a corner point and moves with it.
    let anchors = match operation {
        SketchProfileOperation::Fillet { point, .. }
        | SketchProfileOperation::Chamfer { point, .. } => {
            control_names.extend(ix.driving_parameters([point.as_str()]));
            vec![ix.point(point)]
        }
        _ => Vec::new(),
    };
    Ok(Annotation {
        id: format!("profile-operation-{index}"),
        label,
        kind: AnnotationKind::ProfileOperation,
        status: if profile_error.is_some() {
            AnnotationStatus::Unverified
        } else {
            AnnotationStatus::Driving
        },
        targets,
        parameters: control_names.into_iter().collect(),
        anchors: json!(anchors),
        detail: json!({
            "operation": detail,
            "error": profile_error,
            "description": "Derived profile edit; source \
                constraints remain on their original entities",
        }),
    }
    .into())
}

/// One group per pattern, targeting its source entities and every copy.
pub(super) fn push_patterns(annotations: &mut Vec<Value>, ix: &SceneIndex) -> Result<(), Failure> {
    for pattern in &ix.sketch.patterns {
        let detail = serde_json::to_value(pattern).stage("sketch")?;
        let instances = pattern.instances();
        let copies = (1..=instances)
            .flat_map(|k| {
                pattern
                    .entities()
                    .iter()
                    .map(move |e| pattern.copy_id(k, e))
            })
            .collect::<Vec<_>>();
        let mid = |line: &str| ix.lines.get(line).map(|l| ix.line_midpoint(l));
        let (label, anchor) = match pattern {
            SketchPattern::Mirror { id, axis, .. } => {
                (format!("Mirror {id} about {axis}"), mid(axis))
            }
            SketchPattern::Linear {
                id,
                direction,
                spacing,
                count,
                ..
            } => (
                format!(
                    "Linear {id} × {count} @ {} mm",
                    length_label(spacing.evaluate(ix.parameters).stage("sketch")?.value)
                ),
                mid(direction),
            ),
            SketchPattern::Circular {
                id, center, count, ..
            } => (
                format!(
                    "Circular {id} × {count} @ {:.3}°",
                    pattern
                        .circular_step(ix.parameters)
                        .stage("sketch")?
                        .to_degrees()
                ),
                Some(ix.point(center)),
            ),
        };
        let mut targets = pattern.entities().to_vec();
        targets.extend(copies.iter().cloned());
        annotations.push(
            Annotation {
                id: format!("pattern-{}", pattern.id()),
                label,
                kind: AnnotationKind::Group,
                status: AnnotationStatus::Driving,
                targets,
                parameters: names(&detail),
                anchors: json!(anchor.into_iter().collect::<Vec<_>>()),
                detail: json!({
                    "pattern": detail,
                    "instances": instances + 1,
                    "copies": copies,
                    "description": "Linked copies: source edits move every \
                        instance; copies carry no constraints of their own",
                }),
            }
            .into(),
        );
    }
    Ok(())
}
