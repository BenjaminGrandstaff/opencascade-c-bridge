//! Drawable entities: sampled curves, edited curves and text glyphs.

use super::*;

pub(super) struct Entities {
    /// One JSON entity per sampled curve, edited curve and glyph outline.
    pub(super) entities: Vec<Value>,
    pub(super) edited_curves: Vec<Value>,
    pub(super) curve_edit_error: Option<String>,
    /// One group annotation per text, linking its height and angle.
    pub(super) text_annotations: Vec<Value>,
    /// Native B-spline ID → its first and last sampled points.
    pub(super) native_spline_ends: HashMap<String, [Point; 2]>,
}

pub(super) fn entities(
    session: &Session,
    sketch: &SketchDefinition,
    parameters: &HashMap<String, ParameterValue>,
    solution: &SketchSolution,
    projections: &[Value],
) -> Result<Entities, Failure> {
    let mut entities = sampled_curves(session, sketch, solution)?;
    let (edited_curves, curve_edit_error) = match sketch
        .edited_curve_previews(session, parameters, solution, 32)
    {
        Ok(curves) => (
            curves
                .into_iter()
                .map(|curve| {
                    json!({
                        "id": curve.id,
                        "source": curve.source,
                        "points": curve.points.iter().map(|p| [p.x, p.y, 0.]).collect::<Vec<_>>(),
                    })
                })
                .collect::<Vec<_>>(),
            None,
        ),
        Err(error) => (Vec::new(), Some(error.message)),
    };
    for curve in &edited_curves {
        entities.push(json!({
            "id": format!("edited:{}", curve["id"].as_str().unwrap()),
            "curve_id": curve["id"],
            "source_entity": curve["source"],
            "points": curve["points"],
            "point_ids": [],
        }));
    }
    let text_annotations = text(session, sketch, parameters, solution, &mut entities)?;
    mark_native_splines(sketch, solution, &mut entities);
    let native_spline_ends = entities
        .iter()
        .filter(|e| !e["bspline"].is_null())
        .map(|e| {
            let samples = e["points"].as_array().unwrap();
            let point = |p: &Value| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), 0.];
            (
                e["id"].as_str().unwrap().to_owned(),
                [point(&samples[0]), point(samples.last().unwrap())],
            )
        })
        .collect();
    let external_ids: BTreeSet<_> = projections
        .iter()
        .filter_map(|p| p["definition"]["id"].as_str())
        .collect();
    for entity in &mut entities {
        if external_ids.contains(entity["id"].as_str().unwrap_or("")) {
            entity["external"] = json!(true);
        }
    }
    Ok(Entities {
        entities,
        edited_curves,
        curve_edit_error,
        text_annotations,
        native_spline_ends,
    })
}

/// Each curve sampled at 32 segments, with the IDs of its defining points.
fn sampled_curves(
    session: &Session,
    sketch: &SketchDefinition,
    solution: &SketchSolution,
) -> Result<Vec<Value>, Failure> {
    Ok(sketch
        .preview_curves(session, solution, 32)
        .stage("sketch")?
        .into_iter()
        .map(|(id, points)| {
            json!({
                "id": id,
                "points": points.iter().map(|p| [p.x, p.y, 0.0]).collect::<Vec<_>>(),
                "point_ids": defining_points(sketch, &id),
            })
        })
        .collect())
}

/// The points that define a curve, in the order the viewer drags them.
fn defining_points(sketch: &SketchDefinition, id: &str) -> Vec<String> {
    if let Some(e) = sketch.lines.iter().find(|e| e.id == id) {
        vec![e.start.clone(), e.end.clone()]
    } else if let Some(e) = sketch.arcs.iter().find(|e| e.id == id) {
        vec![e.center.clone(), e.start.clone(), e.end.clone()]
    } else if let Some(e) = sketch.circles.iter().find(|e| e.id == id) {
        vec![e.center.clone(), e.rim.clone()]
    } else if let Some(e) = sketch.ellipses.iter().find(|e| e.id == id) {
        vec![e.center.clone(), e.major.clone(), e.minor.clone()]
    } else {
        sketch
            .splines
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.points.clone())
            .unwrap_or_default()
    }
}

/// Glyph outlines draw as text entities; one annotation per text links its
/// height and angle controls and reports the resolved font file.
fn text(
    session: &Session,
    sketch: &SketchDefinition,
    parameters: &HashMap<String, ParameterValue>,
    solution: &SketchSolution,
    entities: &mut Vec<Value>,
) -> Result<Vec<Value>, Failure> {
    let mut annotations = Vec::new();
    for text_outlines in sketch
        .text_outlines(session, parameters, solution, 8)
        .stage("sketch")?
    {
        let id = text_outlines.id;
        let file = text_outlines.font_file;
        let outlines = text_outlines.outlines;
        let text = sketch.texts.iter().find(|t| t.id == id).expect("text");
        for (k, outline) in outlines.iter().enumerate() {
            entities.push(json!({
                "id": format!("{id}:glyph{k}"),
                "points": outline.iter().map(|p| [p.x, p.y, 0.0]).collect::<Vec<_>>(),
                "point_ids": [text.anchor],
                "text": id,
            }));
        }
        let height = text.height.evaluate(parameters).stage("sketch")?.value;
        annotations.push(
            Annotation {
                id: format!("text-{id}"),
                label: format!("text “{}” {} mm", text.text, length_label(height)),
                kind: AnnotationKind::Group,
                status: AnnotationStatus::Constructed,
                targets: vec![text.anchor.clone()],
                parameters: names(&json!([text.height, text.angle])),
                anchors: json!([point_map_seed(solution, &text.anchor)]),
                detail: json!({
                    "text": text,
                    "font_file": file,
                    "glyph_edges": outlines.len(),
                }),
            }
            .into(),
        );
    }
    Ok(annotations)
}

/// Splines with an explicit basis carry it, their weights and their native
/// endpoint IDs, so the viewer can draw and drag the control polygon.
fn mark_native_splines(
    sketch: &SketchDefinition,
    solution: &SketchSolution,
    entities: &mut [Value],
) {
    let explicit: HashMap<_, _> = sketch
        .splines
        .iter()
        .filter_map(|s| s.basis.as_ref().map(|b| (s.id.as_str(), (s, b))))
        .collect();
    for entity in entities.iter_mut() {
        if let Some((s, b)) = explicit.get(entity["id"].as_str().unwrap()) {
            entity["bspline"] = json!({
                "basis": b,
                "control_points": s.points,
                "endpoints": s.endpoints,
                "evaluated_weights": solution.spline_weights[&s.id],
            });
        }
    }
    for entity in entities.iter_mut() {
        if let Some((s, _)) = explicit.get(entity["id"].as_str().unwrap())
            && let Some(e) = &s.endpoints
        {
            entity["point_ids"]
                .as_array_mut()
                .unwrap()
                .extend([json!(e.start), json!(e.end)]);
        }
    }
}
