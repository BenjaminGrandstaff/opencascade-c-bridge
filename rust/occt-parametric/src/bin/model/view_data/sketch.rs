//! Annotated sketch scenes with solved geometry and constraint diagnostics.
//!
//! [`sketch_scene`] solves the sketch once, indexes it, and runs each stage
//! in turn. Every stage appends to one annotation list, and the order is
//! part of the output: the viewer lists annotations in it, and conflict
//! groups refer back to constraint annotations pushed before them.

use super::*;

mod constraints;
mod diagnosis;
mod entities;
mod index;
mod points;
mod profile;
mod references;
mod shapes;

use index::{Contacts, Point, SceneIndex};

#[allow(clippy::too_many_arguments)]
pub(super) fn sketch_scene(
    session: &Session,
    instance: &str,
    feature: &str,
    sketch: &SketchDefinition,
    closed: bool,
    parameters: &HashMap<String, ParameterValue>,
    controls: &BTreeMap<String, Value>,
    support: Option<Value>,
    projections: Vec<Value>,
    budget: &mut Budget,
) -> Result<Value, Failure> {
    // Shapes are annotated as authored; everything else on the sketch with
    // its pattern copies expanded.
    let shapes = sketch.shapes.clone();
    let expanded = sketch.with_pattern_copies(parameters).stage("sketch")?;
    let sketch = expanded.as_ref();
    let solution = sketch.solve(parameters).stage("sketch")?;
    let acceptance_error = sketch
        .check_acceptance(&solution)
        .err()
        .map(|e| e.to_string());
    let checks = sketch
        .constraint_checks(parameters, &solution)
        .stage("sketch")?;
    let contacts = Contacts::new(sketch, parameters, &solution)?;
    let entities::Entities {
        entities,
        edited_curves,
        curve_edit_error,
        text_annotations,
        native_spline_ends,
    } = entities::entities(session, sketch, parameters, &solution, &projections)?;
    let ix = SceneIndex::new(sketch, parameters, &solution);

    let mut annotations = text_annotations;
    let source_fixed = references::push_references(
        &mut annotations,
        &ix,
        support.as_ref(),
        &projections,
        &native_spline_ends,
    );
    constraints::push_constraints(&mut annotations, &ix, &contacts, &checks)?;
    shapes::push_shapes(&mut annotations, &ix, &shapes)?;
    shapes::push_measurements(&mut annotations, &ix)?;
    diagnosis::push_diagnosis(&mut annotations, &ix, acceptance_error.as_deref());
    points::push_points(&mut annotations, &ix, controls, &source_fixed);
    let (edited_profile, profile_error) =
        profile::edited_profile(session, &ix, closed, curve_edit_error.as_ref());
    profile::push_profile_edits(
        &mut annotations,
        &ix,
        &edited_profile,
        profile_error.as_ref(),
    )?;
    profile::push_patterns(&mut annotations, &ix)?;

    check_budget(
        &mut budget.vertices,
        vertex_count(&entities, &annotations, &ix, &edited_profile),
        "vertex",
    )?;
    check_budget(&mut budget.annotations, annotations.len(), "annotation")?;
    Ok(json!({
        "kind": "sketch",
        "instance": instance,
        "feature": feature,
        "title": format!("{instance}/{feature} — {}", sketch.id),
        "sketch": sketch.id,
        "face_support": support,
        "projections": projections,
        "bounds": bounds(&ix, &edited_profile, &entities),
        "entities": entities,
        "edited_profile": edited_profile,
        "profile_error": profile_error,
        "acceptance": sketch.acceptance,
        "acceptance_error": acceptance_error,
        "profile_operations": sketch.profile_operations,
        "region_discovery": sketch.region_discovery,
        "region_edits": sketch.region_edits,
        "curve_operations": sketch.curve_operations,
        "edited_curves": edited_curves,
        "curve_edit_error": curve_edit_error,
        "holes": sketch.holes,
        "patterns": sketch.patterns,
        "points": ix.point_map,
        "parameters": controls,
        "annotations": annotations,
        "solver": {
            "solved": solution.solved,
            "accepted": acceptance_error.is_none(),
            "iterations": solution.iterations,
            "max_residual": solution.max_residual,
            "free_degrees": solution.free_degrees,
            "diagnosis": solution.diagnosis,
            "report": solution.solver_report,
            "redundant_equations": solution.redundant_equations,
        },
        "coordinate_system": "sketch-local XY millimeters",
    }))
}

/// Vertices the viewer will draw: curve samples and control points, angle
/// arcs, solved points and the edited profile.
fn vertex_count(
    entities: &[Value],
    annotations: &[Value],
    ix: &SceneIndex,
    edited_profile: &[Vec<Point>],
) -> usize {
    entities
        .iter()
        .map(|e| {
            e["points"].as_array().map_or(0, Vec::len)
                + e["bspline"]["control_points"]
                    .as_array()
                    .map_or(0, Vec::len)
        })
        .sum::<usize>()
        + annotations
            .iter()
            .map(|a| a["detail"]["angular_arc"].as_array().map_or(0, Vec::len))
            .sum::<usize>()
        + ix.point_map.len()
        + edited_profile.iter().map(Vec::len).sum::<usize>()
}

/// Axis-aligned bounds of the solved points, edited profile and entities.
fn bounds(ix: &SceneIndex, edited_profile: &[Vec<Point>], entities: &[Value]) -> [Point; 2] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut include = |p: Point| {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    };
    ix.point_map.values().copied().for_each(&mut include);
    edited_profile
        .iter()
        .flatten()
        .copied()
        .for_each(&mut include);
    for e in entities {
        for p in e["points"].as_array().into_iter().flatten() {
            include([0, 1, 2].map(|i| p[i].as_f64().unwrap()));
        }
    }
    [min, max]
}

/// A solved sketch point in the scene's sketch-local coordinates.
fn point_map_seed(solution: &SketchSolution, id: &str) -> [f64; 3] {
    let p = solution.points[id];
    [p.x, p.y, 0.0]
}
