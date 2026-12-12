//! Sketch faces and wires on their datum or face support.

use super::*;

/// Resolves the sketch's plane, materializes its projections, and builds it
/// on that plane with `build`.
fn execute_sketch<'session>(
    execution: &Execution<'_, 'session>,
    sketch: &SketchDefinition,
    build: impl FnOnce(&SketchDefinition, Option<ResolvedDatum>) -> Result<Shape<'session>, ModelError>,
) -> Result<Shape<'session>, ModelError> {
    let Execution {
        session,
        datums,
        definitions,
        feature,
        parameters,
        shapes,
    } = *execution;
    sketch_datum(datums, &feature.operation)?;
    let datum = sketch_support::resolve(session, sketch, parameters, shapes, definitions)?;
    if sketch.projections.is_empty() {
        return build(sketch, datum);
    }
    let resolved =
        sketch_projection::materialize(session, sketch, parameters, shapes, definitions, datum)?;
    build(&resolved, datum)
}

impl ExecuteOperation for SketchFaceOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let Execution {
            session,
            parameters,
            ..
        } = *execution;
        execute_sketch(execution, &self.sketch, |sketch, datum| {
            sketch.face_on_plane(session, parameters, datum)
        })
    }
}

impl ExecuteOperation for SketchWireOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let Execution {
            session,
            parameters,
            ..
        } = *execution;
        execute_sketch(execution, &self.sketch, |sketch, datum| {
            sketch.wire(session, parameters, datum)
        })
    }
}

impl ExecuteOperation for SketchOpenWireOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let Execution {
            session,
            parameters,
            ..
        } = *execution;
        execute_sketch(execution, &self.sketch, |sketch, datum| {
            sketch.open_wire(session, parameters, datum)
        })
    }
}
