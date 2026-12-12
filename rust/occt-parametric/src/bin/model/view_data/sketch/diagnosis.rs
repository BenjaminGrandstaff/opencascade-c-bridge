//! What the solver found: each constraint's local role, free motions,
//! conflict groups, the solve report, and strict acceptance.
//!
//! These are local, linearized findings. The descriptions the viewer shows
//! say so: a free motion is not a finite edit and a conflict group is not
//! proof that the nonlinear sketch has no solution.

use super::*;

/// Marks constraint annotations with their diagnosed role, then pushes the
/// free-motion, conflict-group, solver-report and acceptance annotations.
pub(super) fn push_diagnosis(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    acceptance_error: Option<&str>,
) {
    mark_constraint_roles(annotations, &ix.solution.diagnosis);
    for (index, motion) in ix.solution.diagnosis.free_motions.iter().enumerate() {
        annotations.push(free_motion(ix, index, motion));
    }
    // Conflict groups gather the constraint annotations pushed so far.
    let constraint_annotations = annotations
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            a["detail"]["constraint_index"]
                .as_u64()
                .map(|c| (c as usize, i))
        })
        .collect::<HashMap<_, _>>();
    for (index, group) in ix.solution.diagnosis.conflict_groups.iter().enumerate() {
        let group = conflict_group(ix, annotations, &constraint_annotations, index, group);
        annotations.push(group);
    }
    annotations.push(solver_report(ix));
    if ix.sketch.acceptance == SketchAcceptance::FullyConstrained {
        annotations.push(acceptance(ix, acceptance_error));
    }
}

fn mark_constraint_roles(annotations: &mut [Value], diagnosis: &SketchDiagnosis) {
    let mut memberships = HashMap::<usize, Vec<usize>>::new();
    for (group_index, group) in diagnosis.conflict_groups.iter().enumerate() {
        for source in &group.sources {
            if let SketchEquationSource::Constraint { index } = source {
                memberships.entry(*index).or_default().push(group_index);
            }
        }
    }
    let redundant = diagnosis
        .locally_redundant_constraints
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let fixed = diagnosis
        .fixed_satisfied_constraints
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    for annotation in annotations {
        let Some(index) = annotation["detail"]["constraint_index"]
            .as_u64()
            .map(|i| i as usize)
        else {
            continue;
        };
        let role = if annotation["detail"]["by_construction"] == true {
            "constructed"
        } else if redundant.contains(&index) {
            "locally_redundant"
        } else if fixed.contains(&index) {
            "fixed_geometry"
        } else {
            "measured_equation"
        };
        annotation["detail"]["diagnosis"] = json!({
            "local_role": role,
            "conflict_groups": memberships.get(&index).cloned().unwrap_or_default(),
            "local_analysis_only": true,
        });
    }
}

fn free_motion(ix: &SceneIndex, index: usize, motion: &SketchFreeMotion) -> Value {
    let origin = ix.point(&motion.coordinate.point);
    let direction = motion
        .points
        .iter()
        .find(|p| p.point == motion.coordinate.point)
        .unwrap();
    Annotation {
        id: format!("free-motion-{index}"),
        label: format!(
            "Free motion {} · {} {:?} (local)",
            index + 1,
            motion.coordinate.point,
            motion.coordinate.axis
        ),
        kind: AnnotationKind::Constraint,
        status: AnnotationStatus::Unverified,
        targets: motion.points.iter().map(|p| p.point.clone()).collect(),
        parameters: Vec::new(),
        anchors: json!([
            origin,
            [origin[0] + direction.dx, origin[1] + direction.dy, 0.]
        ]),
        detail: json!({
            "free_motion": motion,
            "description": "Representative direction in the final Jacobian nullspace. \
                A local direction is not a finite edit or a global degree-of-freedom proof.",
        }),
    }
    .into()
}

/// A conflict group highlights its constraints' targets and controls and
/// up to 8 of their anchors.
fn conflict_group(
    ix: &SceneIndex,
    annotations: &[Value],
    constraint_annotations: &HashMap<usize, usize>,
    index: usize,
    group: &SketchConflictGroup,
) -> Value {
    let strings = |value: &Value| {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let mut targets = BTreeSet::new();
    let mut anchors = Vec::new();
    let mut parameters = BTreeSet::new();
    for source in &group.sources {
        match source {
            SketchEquationSource::Constraint { index } => {
                if let Some(annotation) = constraint_annotations
                    .get(index)
                    .and_then(|i| annotations.get(*i))
                {
                    targets.extend(strings(&annotation["targets"]));
                    parameters.extend(strings(&annotation["parameters"]));
                    anchors.extend(
                        annotation["anchors"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .take(3)
                            .cloned(),
                    );
                }
            }
            SketchEquationSource::ArcRadii { entity }
            | SketchEquationSource::EllipseAxes { entity }
            | SketchEquationSource::SplineEndpoints { entity } => {
                targets.insert(entity.clone());
            }
            SketchEquationSource::PatternLink { point, .. } => {
                targets.insert(point.clone());
                if let Some(p) = ix.point_map.get(point) {
                    anchors.push(json!(p));
                }
            }
        }
    }
    anchors.truncate(8);
    Annotation {
        id: format!("conflict-group-{index}"),
        label: format!(
            "Conflict group {} · {}",
            index + 1,
            group.evidence.replace('_', " ")
        ),
        kind: AnnotationKind::Constraint,
        status: AnnotationStatus::Failed,
        targets: targets.into_iter().collect(),
        parameters: parameters.into_iter().collect(),
        anchors: json!(anchors),
        detail: json!({
            "conflict_group": group,
            "description": "Related equations disagree at the current iterate. Linearized \
                groups are local evidence, not minimal conflict sets or a proof that the \
                nonlinear sketch has no solution.",
        }),
    }
    .into()
}

fn solver_report(ix: &SceneIndex) -> Value {
    let solution = ix.solution;
    Annotation {
        id: "solver-report".into(),
        label: if solution.solved {
            format!(
                "Constraints solved · {} steps",
                solution.solver_report.accepted_steps
            )
        } else {
            format!("Solve stopped · {:?}", solution.solver_report.termination)
        },
        kind: AnnotationKind::Constraint,
        status: if solution.solved {
            AnnotationStatus::Passed
        } else {
            AnnotationStatus::Failed
        },
        targets: Vec::new(),
        parameters: Vec::new(),
        anchors: json!(first_point(ix).into_iter().collect::<Vec<_>>()),
        detail: json!({
            "report": solution.solver_report,
            "description": "Bounded local solve. Stopping without convergence is not proof \
                of a global constraint conflict; strict acceptance also requires a reliable \
                local rank.",
        }),
    }
    .into()
}

/// The strict-acceptance check for a sketch that must be fully constrained,
/// anchored at its first free point.
fn acceptance(ix: &SceneIndex, error: Option<&str>) -> Value {
    let solution = ix.solution;
    let targets = solution
        .diagnosis
        .free_coordinates
        .iter()
        .map(|c| c.point.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(128)
        .collect::<Vec<_>>();
    let anchor = targets
        .first()
        .and_then(|id| ix.point_map.get(id))
        .or_else(|| first_point(ix));
    Annotation {
        id: "acceptance-policy".into(),
        label: format!("Strict sketch · {} free", solution.free_degrees),
        kind: AnnotationKind::Constraint,
        status: if error.is_some() {
            AnnotationStatus::Failed
        } else {
            AnnotationStatus::Passed
        },
        targets,
        parameters: Vec::new(),
        anchors: json!(anchor.into_iter().collect::<Vec<_>>()),
        detail: json!({
            "acceptance": ix.sketch.acceptance,
            "accepted": error.is_none(),
            "error": error,
            "free_degrees": solution.free_degrees,
            "description": "Requires zero local free degrees across all sketch points, \
                including construction geometry.",
        }),
    }
    .into()
}

/// The solved position of the sketch's first point, if it has one.
fn first_point<'i>(ix: &'i SceneIndex) -> Option<&'i Point> {
    ix.sketch
        .points
        .first()
        .and_then(|p| ix.point_map.get(&p.id))
}
