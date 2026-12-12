//! Face unification and splitting a body by a plane.

use super::*;

impl ExecuteOperation for UnifyOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let UnifyOperation {
            input,
            linear_tolerance,
            angular_tolerance,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .unify_same_domain(
                shape(shapes, input)?,
                scalar(linear_tolerance, parameters, Dimension::Length)?,
                scalar(angular_tolerance, parameters, Dimension::Scalar)?,
            )
            .map_err(Into::into)
    }
}

impl ExecuteOperation for SplitOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let SplitOperation {
            input,
            origin,
            normal,
            keep,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        split::execute(
            session,
            shape(shapes, input)?,
            vector(origin, parameters, Dimension::Length)?,
            vector(normal, parameters, Dimension::Scalar)?,
            *keep,
        )
    }
}
