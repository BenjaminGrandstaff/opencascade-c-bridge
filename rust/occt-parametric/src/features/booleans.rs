//! Boolean combinations, groups, sewing and solid making.

use super::*;

impl ExecuteOperation for FuseOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let FuseOperation { left, right } = self;
        let Execution {
            session,
            definitions,
            shapes,
            ..
        } = *execution;
        let result = session
            .fuse(shape(shapes, left)?, shape(shapes, right)?)
            .map_err(|error| ModelError::from(error).locate_operands([left, right]))?;
        retain_group_history(session, result, &[left, right], shapes, definitions)
    }
}

impl ExecuteOperation for CutOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let CutOperation { object, tool } = self;
        let Execution {
            session,
            definitions,
            shapes,
            ..
        } = *execution;
        let result = session
            .cut(shape(shapes, object)?, shape(shapes, tool)?)
            .map_err(|error| ModelError::from(error).locate_operands([object, tool]))?;
        retain_group_history(session, result, &[object, tool], shapes, definitions)
    }
}

impl ExecuteOperation for CommonOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let CommonOperation { left, right } = self;
        let Execution {
            session,
            definitions,
            shapes,
            ..
        } = *execution;
        let result = session
            .common(shape(shapes, left)?, shape(shapes, right)?)
            .map_err(|error| ModelError::from(error).locate_operands([left, right]))?;
        retain_group_history(session, result, &[left, right], shapes, definitions)
    }
}

impl ExecuteOperation for CompoundOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let CompoundOperation { inputs } = self;
        let Execution {
            session, shapes, ..
        } = *execution;
        if inputs.is_empty() || inputs.len() > 10_000 {
            return Err(ModelError::new("compound requires 1 to 10000 inputs"));
        }
        let unique: std::collections::HashSet<_> = inputs.iter().collect();
        if unique.len() != inputs.len() {
            return Err(ModelError::new("compound input IDs must be distinct"));
        }
        let children = inputs
            .iter()
            .map(|input| shape(shapes, input))
            .collect::<Result<Vec<_>, _>>()?;
        let grouped = session.create_compound(&children)?;
        if !session.is_valid(&grouped)? {
            return Err(ModelError::new("compound contains invalid geometry"));
        }
        Ok(grouped)
    }
}

impl ExecuteOperation for SewOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let SewOperation { inputs, tolerance } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        let inputs = inputs
            .iter()
            .map(|input| shape(shapes, input))
            .collect::<Result<Vec<_>, _>>()?;
        session
            .sew(&inputs, scalar(tolerance, parameters, Dimension::Length)?)
            .map_err(Into::into)
    }
}

impl ExecuteOperation for MakeSolidOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let MakeSolidOperation { shells } = self;
        let Execution {
            session, shapes, ..
        } = *execution;
        let shells = shells
            .iter()
            .map(|shell| shape(shapes, shell))
            .collect::<Result<Vec<_>, _>>()?;
        session.make_solid_from_shells(&shells).map_err(Into::into)
    }
}

/// Compose each directly grouped operand once. Native composition uses indexed
/// topology/history sets; cost follows expanded relations, not repeated copies.
fn retain_group_history<'a>(
    session: &'a Session,
    mut result: Shape<'a>,
    inputs: &[&String],
    shapes: &HashMap<String, Shape<'a>>,
    definitions: &Features<'_>,
) -> Result<Shape<'a>, ModelError> {
    for input in inputs {
        if is_group(input, definitions) {
            result = session.compose_history(&result, shape(shapes, input)?)?;
        }
    }
    Ok(result)
}
