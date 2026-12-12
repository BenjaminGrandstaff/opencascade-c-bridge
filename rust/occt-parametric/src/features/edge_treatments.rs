//! Fillets and chamfers on selected edges.

use super::*;

impl ExecuteOperation for FilletOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let FilletOperation {
            input,
            edges,
            radius,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        execute_fillet(
            session,
            shape(shapes, input)?,
            edges,
            scalar(radius, parameters, Dimension::Length)?,
            parameters,
            shapes,
            definitions,
        )
    }
}

impl ExecuteOperation for VariableFilletOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let VariableFilletOperation {
            input,
            edges,
            start_radius,
            end_radius,
            stations,
            spine_direction,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        variable_fillet::execute(
            session,
            shape(shapes, input)?,
            edges,
            variable_fillet::evaluate_law(
                start_radius,
                end_radius,
                stations,
                spine_direction,
                parameters,
            )?,
            parameters,
            shapes,
            definitions,
        )
    }
}

impl ExecuteOperation for ChamferOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let ChamferOperation {
            input,
            edges,
            distance,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        execute_chamfer(
            session,
            shape(shapes, input)?,
            edges,
            scalar(distance, parameters, Dimension::Length)?,
            parameters,
            shapes,
            definitions,
        )
    }
}

fn execute_fillet<'session>(
    session: &'session Session,
    input: &Shape<'session>,
    selectors: &[EdgeSelector],
    radius: f64,
    parameters: &HashMap<String, ParameterValue>,
    shapes: &HashMap<String, Shape<'session>>,
    definitions: &Features<'_>,
) -> Result<Shape<'session>, ModelError> {
    let (selected, sizes) = resolve_edge_selectors(
        session,
        input,
        selectors,
        parameters,
        shapes,
        "fillet",
        definitions,
    )?;
    let references = selected.iter().collect::<Vec<_>>();
    let result = session
        .fillet(input, &references, radius)
        .map_err(|error| ModelError::from(error).locate_selections(&sizes, "edge"));
    cleanup_shapes(session, selected);
    result
}

fn execute_chamfer<'session>(
    session: &'session Session,
    input: &Shape<'session>,
    selectors: &[EdgeSelector],
    distance: f64,
    parameters: &HashMap<String, ParameterValue>,
    shapes: &HashMap<String, Shape<'session>>,
    definitions: &Features<'_>,
) -> Result<Shape<'session>, ModelError> {
    let (selected, sizes) = resolve_edge_selectors(
        session,
        input,
        selectors,
        parameters,
        shapes,
        "chamfer",
        definitions,
    )?;
    let references = selected.iter().collect::<Vec<_>>();
    let result = session
        .chamfer(input, &references, distance)
        .map_err(|error| ModelError::from(error).locate_selections(&sizes, "edge"));
    cleanup_shapes(session, selected);
    result
}
