//! Offsets, hollowing, thickening and draft.

use super::*;

impl ExecuteOperation for OffsetOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let OffsetOperation {
            input,
            distance,
            tolerance,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        session
            .offset(
                shape(shapes, input)?,
                scalar(distance, parameters, Dimension::Length)?,
                scalar(tolerance, parameters, Dimension::Length)?,
            )
            .map_err(Into::into)
    }
}

impl ExecuteOperation for HollowOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let HollowOperation {
            input,
            faces,
            thickness,
            tolerance,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        execute_hollow(
            session,
            shape(shapes, input)?,
            faces,
            (
                scalar(thickness, parameters, Dimension::Length)?,
                scalar(tolerance, parameters, Dimension::Length)?,
            ),
            parameters,
            shapes,
            definitions,
        )
    }
}

impl ExecuteOperation for ThickenOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let ThickenOperation {
            input,
            thickness,
            side,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        thicken::execute(
            session,
            shape(shapes, input)?,
            scalar(thickness, parameters, Dimension::Length)?,
            *side,
        )
    }
}

impl ExecuteOperation for DraftOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let DraftOperation {
            input,
            faces,
            neutral_origin,
            neutral_normal,
            pull_direction,
            angle_radians,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        let input = shape(shapes, input)?;
        let options = occt_bridge::DraftOptions {
            neutral_origin: vector(neutral_origin, parameters, Dimension::Length)?,
            neutral_normal: vector(neutral_normal, parameters, Dimension::Scalar)?,
            pull_direction: vector(pull_direction, parameters, Dimension::Scalar)?,
            angle_radians: scalar(angle_radians, parameters, Dimension::Scalar)?,
        };
        if session.subshape_count(input, ShapeType::Solid)? != 1 || !session.is_valid(input)? {
            return Err(ModelError::new("draft input must contain one valid solid"));
        }
        if faces.is_empty() {
            return Err(ModelError::new("draft requires at least one face selector"));
        }
        let mut selected = Vec::new();
        let mut sizes = Vec::new();
        for selector in faces {
            let matches =
                resolve_face_selector(session, input, selector, parameters, shapes, definitions)?;
            sizes.push(matches.len());
            selected.extend(matches);
        }
        let references = selected.iter().collect::<Vec<_>>();
        let result = session
            .draft(input, &references, options)
            .map_err(|error| ModelError::from(error).locate_selections(&sizes, "face"))?;
        if session.subshape_count(&result, ShapeType::Solid)? != 1
            || !session.is_valid(&result)?
            || session.volume(&result)? <= 0.0
        {
            return Err(ModelError::new(
                "draft must leave one valid solid with positive volume",
            ));
        }
        Ok(result)
    }
}

fn execute_hollow<'session>(
    session: &'session Session,
    input: &Shape<'session>,
    selectors: &[FaceSelector],
    (thickness, tolerance): (f64, f64),
    parameters: &HashMap<String, ParameterValue>,
    shapes: &HashMap<String, Shape<'session>>,
    definitions: &Features<'_>,
) -> Result<Shape<'session>, ModelError> {
    if selectors.is_empty() {
        return Err(ModelError::new(
            "hollow requires at least one face selector",
        ));
    }
    let mut selected = Vec::new();
    let mut sizes = Vec::with_capacity(selectors.len());
    for selector in selectors {
        match resolve_face_selector(session, input, selector, parameters, shapes, definitions) {
            Ok(faces) => {
                sizes.push(faces.len());
                selected.extend(faces);
            }
            Err(error) => {
                cleanup_shapes(session, selected);
                return Err(error);
            }
        }
    }
    let references = selected.iter().collect::<Vec<_>>();
    let result = session
        .hollow(input, &references, thickness, tolerance)
        .map_err(|error| ModelError::from(error).locate_selections(&sizes, "face"));
    cleanup_shapes(session, selected);
    result
}
