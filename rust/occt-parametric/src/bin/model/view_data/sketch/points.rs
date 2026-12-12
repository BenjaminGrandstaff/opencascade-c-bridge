//! Fixed points and the parameters behind each point's coordinates.

use super::*;

/// For every point: a "fixed" marker when the author fixed it (projected
/// junctions and intersections are fixed by their source and get none),
/// then one parameter annotation per name in its coordinate expressions.
pub(super) fn push_points(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    controls: &BTreeMap<String, Value>,
    source_fixed: &BTreeSet<String>,
) {
    for p in &ix.sketch.points {
        let control_names =
            p.x.parameter_names()
                .into_iter()
                .chain(p.y.parameter_names())
                .map(str::to_owned)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
        let anchor = json!([ix.point(&p.id)]);
        if p.fixed && !source_fixed.contains(&p.id) {
            annotations.push(
                Annotation {
                    id: format!("fixed-{}", p.id),
                    label: format!("fixed {}", p.id),
                    kind: AnnotationKind::Constraint,
                    status: AnnotationStatus::Fixed,
                    targets: vec![p.id.clone()],
                    parameters: control_names.clone(),
                    anchors: anchor.clone(),
                    detail: json!({
                        "point": p.id,
                        "fixed": true,
                    }),
                }
                .into(),
            );
        }
        let (status, coordinate_role) = if p.fixed {
            (AnnotationStatus::Driving, "fixed driving coordinate")
        } else {
            (
                AnnotationStatus::Initial,
                "initial guess; constraints may move this point",
            )
        };
        for name in control_names {
            annotations.push(
                Annotation {
                    id: format!("parameter-{}-{name}", p.id),
                    label: name.clone(),
                    kind: AnnotationKind::Parameter,
                    status,
                    targets: vec![p.id.clone()],
                    parameters: vec![name.clone()],
                    anchors: anchor.clone(),
                    detail: json!({
                        "point": p.id,
                        "parameter": name,
                        "control": controls.get(&name),
                        "coordinate_role": coordinate_role,
                    }),
                }
                .into(),
            );
        }
    }
}
