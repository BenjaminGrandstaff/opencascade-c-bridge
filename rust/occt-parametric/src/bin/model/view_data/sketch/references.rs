//! Annotations for what the sketch is attached to or built from: its face
//! support, projected references and their fixed junction and intersection
//! points, and native B-splines.

use super::*;

/// Pushes the reference annotations in viewer order and returns the IDs of
/// projected junction and intersection points, which are fixed by their
/// source rather than by the author.
pub(super) fn push_references(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    support: Option<&Value>,
    projections: &[Value],
    native_spline_ends: &HashMap<String, [Point; 2]>,
) -> BTreeSet<String> {
    if let Some(support) = support {
        annotations.push(face_support(support));
    }
    for projection in projections {
        annotations.push(projection_group(ix, projection));
    }
    let mut fixed_points = BTreeSet::new();
    for projection in projections {
        junctions(annotations, ix, projection, &mut fixed_points);
    }
    for projection in projections {
        intersections(annotations, ix, projection, projections, &mut fixed_points);
    }
    for spline in &ix.sketch.splines {
        if let Some(basis) = &spline.basis {
            annotations.push(spline_basis(ix, spline, basis));
        }
    }
    for spline in &ix.sketch.splines {
        if let Some(endpoints) = &spline.endpoints {
            annotations.push(spline_endpoints(
                ix,
                spline,
                endpoints,
                native_spline_ends[spline.id.as_str()],
            ));
        }
    }
    fixed_points
}

fn face_support(support: &Value) -> Value {
    Annotation {
        id: "sketch-face-support".into(),
        label: "Face-attached sketch".into(),
        kind: AnnotationKind::Group,
        status: if support["status"] == "resolved" {
            AnnotationStatus::Constructed
        } else {
            AnnotationStatus::Unverified
        },
        targets: vec![],
        parameters: names(&support["definition"]),
        anchors: json!([]),
        detail: support.clone(),
    }
    .into()
}

fn projection_id(projection: &Value) -> &str {
    projection["definition"]["id"]
        .as_str()
        .expect("projection ID")
}

/// The parameters of the source geometry a projection was taken from.
fn source_parameters(projection: &Value) -> impl Iterator<Item = String> + '_ {
    projection["source_parameters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str().map(str::to_owned))
}

fn projection_group(ix: &SceneIndex, projection: &Value) -> Value {
    let id = projection_id(projection);
    let anchor = ix
        .point_map
        .get(&format!("{id}:center"))
        .copied()
        .or_else(|| {
            let a = ix.point_map.get(&format!("{id}:start"))?;
            let b = ix.point_map.get(&format!("{id}:end"))?;
            Some([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, 0.0])
        });
    Annotation {
        id: format!("projection-{id}"),
        label: format!("Projected {id}"),
        kind: AnnotationKind::Group,
        status: AnnotationStatus::Constructed,
        targets: vec![id.into()],
        parameters: source_parameters(projection).collect(),
        anchors: json!(anchor.into_iter().collect::<Vec<_>>()),
        detail: projection.clone(),
    }
    .into()
}

fn junctions(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    projection: &Value,
    fixed_points: &mut BTreeSet<String>,
) {
    let Some(id) = projection["definition"]["id"].as_str() else {
        return;
    };
    for junction in projection["definition"]["junctions"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let name = junction["id"].as_str().expect("junction ID");
        let point_id = format!("{id}:junction:{name}");
        fixed_points.insert(point_id.clone());
        if let Some(p) = ix.point_map.get(&point_id) {
            annotations.push(
                Annotation {
                    id: format!("junction-{id}-{name}"),
                    label: format!("Junction {name}"),
                    kind: AnnotationKind::Group,
                    status: AnnotationStatus::Constructed,
                    targets: vec![id.into(), point_id.clone()],
                    parameters: source_parameters(projection).collect(),
                    anchors: json!([p]),
                    detail: json!({
                        "junction": junction,
                        "point": point_id,
                        "source": projection["definition"]["input"],
                        "coordinates_mm": p,
                        "fixed": true,
                        "match": "unique source-space junction",
                        "topology": "fixed reference point; composite spline topology is unchanged",
                    }),
                }
                .into(),
            );
        }
    }
}

fn intersections(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    projection: &Value,
    projections: &[Value],
    fixed_points: &mut BTreeSet<String>,
) {
    let id = projection_id(projection);
    for reference in projection["definition"]["intersections"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let name = reference["id"].as_str().expect("intersection ID");
        let other = reference["other"].as_str().expect("other projection");
        let point_id = format!("{id}:intersection:{name}");
        fixed_points.insert(point_id.clone());
        let mut controls: BTreeSet<String> = source_parameters(projection).collect();
        if let Some(other) = projections.iter().find(|p| p["definition"]["id"] == other) {
            controls.extend(source_parameters(other));
        }
        if let Some(p) = ix.point_map.get(&point_id) {
            annotations.push(
                Annotation {
                    id: format!("intersection-{id}-{name}"),
                    label: format!("Intersection {name}"),
                    kind: AnnotationKind::Group,
                    status: AnnotationStatus::Constructed,
                    targets: vec![id.into(), other.into(), point_id.clone()],
                    parameters: controls.into_iter().collect(),
                    anchors: json!([p]),
                    detail: json!({
                        "intersection": reference,
                        "point": point_id,
                        "coordinates_mm": p,
                        "fixed": true,
                        "match": "unique finite projected crossing",
                        "topology": "fixed reference point; curve topology is unchanged",
                    }),
                }
                .into(),
            );
        }
    }
}

fn spline_basis(ix: &SceneIndex, spline: &SketchSpline, basis: &SketchBSplineBasis) -> Value {
    let mut parameters: BTreeSet<String> = names(&json!(basis)).into_iter().collect();
    parameters.extend(ix.point_parameters(spline.points.iter().map(String::as_str)));
    let kind = if basis.periodic {
        "Periodic "
    } else if basis.non_clamped {
        "Non-clamped "
    } else {
        ""
    };
    Annotation {
        id: format!("bspline-{}", spline.id),
        label: format!("{kind}B-spline degree {}", basis.degree),
        kind: AnnotationKind::Group,
        status: AnnotationStatus::Constructed,
        targets: vec![spline.id.clone()],
        parameters: parameters.into_iter().collect(),
        anchors: json!([ix.point(&spline.points[0])]),
        detail: json!({
            "basis": basis,
            "control_points": spline.points,
            "evaluated_weights": ix.solution.spline_weights[&spline.id],
            "periodic": basis.periodic,
        }),
    }
    .into()
}

/// How far the solved endpoint points sit from the spline's sampled ends.
fn spline_endpoints(
    ix: &SceneIndex,
    spline: &SketchSpline,
    endpoints: &SketchSplineEndpoints,
    samples: [Point; 2],
) -> Value {
    let mut residual = 0_f64;
    let mut anchors = Vec::new();
    for (id, q) in [(&endpoints.start, samples[0]), (&endpoints.end, samples[1])] {
        let p = ix.point(id);
        residual = residual.max((p[0] - q[0]).abs()).max((p[1] - q[1]).abs());
        anchors.extend([p, q]);
    }
    Annotation {
        id: format!("bspline-endpoints-{}", spline.id),
        label: "Native spline endpoints".into(),
        kind: AnnotationKind::Constraint,
        status: if residual <= 1e-9 {
            AnnotationStatus::Passed
        } else {
            AnnotationStatus::Failed
        },
        targets: vec![
            spline.id.clone(),
            endpoints.start.clone(),
            endpoints.end.clone(),
        ],
        parameters: vec![],
        anchors: json!(anchors),
        detail: json!({
            "endpoints": endpoints,
            "max_residual": residual,
            "residual_unit": "mm",
            "by_construction": false,
            "tolerance": 1e-9,
        }),
    }
    .into()
}
