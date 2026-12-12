//! Rigid moves and uniform scaling of a shape.

use super::*;

impl ExecuteOperation for TranslateOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let TranslateOperation { input, offset } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .translate(
                shape(shapes, input)?,
                vector(offset, parameters, Dimension::Length)?,
            )
            .map_err(Into::into)
    }
}

impl ExecuteOperation for RotateOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let RotateOperation {
            input,
            origin,
            axis,
            angle_radians,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .rotate(
                shape(shapes, input)?,
                vector(origin, parameters, Dimension::Length)?,
                vector(axis, parameters, Dimension::Scalar)?,
                scalar(angle_radians, parameters, Dimension::Scalar)?,
            )
            .map_err(Into::into)
    }
}

impl ExecuteOperation for MirrorOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let MirrorOperation {
            input,
            origin,
            normal,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .mirror(
                shape(shapes, input)?,
                vector(origin, parameters, Dimension::Length)?,
                vector(normal, parameters, Dimension::Scalar)?,
            )
            .map_err(Into::into)
    }
}

impl ExecuteOperation for ScaleOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let ScaleOperation {
            input,
            center,
            factor,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .scale(
                shape(shapes, input)?,
                vector(center, parameters, Dimension::Length)?,
                scalar(factor, parameters, Dimension::Scalar)?,
            )
            .map_err(Into::into)
    }
}
