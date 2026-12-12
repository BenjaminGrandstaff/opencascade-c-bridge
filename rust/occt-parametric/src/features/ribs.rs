//! Bounded reinforcing walls with explicit closure or uniform first contact.

use super::*;
use crate::assembly::{dot, scale, unit};

pub(super) enum ProfileClosure {
    Closed,
    Offset(Vec3),
    ToNext {
        direction: Vec3,
        maximum_length: f64,
    },
}

pub(super) fn execute_rib<'session>(
    session: &'session Session,
    input: &Shape<'_>,
    profile: &Shape<'_>,
    thickness: f64,
    direction: Vec3,
    thickness_mode: RibThicknessMode,
    closure: ProfileClosure,
) -> Result<Shape<'session>, ModelError> {
    if thickness <= 0.0 || !thickness.is_finite() {
        return Err(ModelError::new("rib thickness must be finite and positive"));
    }
    let direction = unit(direction)?;
    if session.subshape_count(input, ShapeType::Solid)? != 1 || !session.is_valid(input)? {
        return Err(ModelError::new("rib input must contain one valid solid"));
    }
    let temporary = temporary_profile_face(session, input, profile, &closure)?;
    let face = temporary.as_ref().unwrap_or(profile);
    if !session.face_is_planar(face)? || !session.is_valid(face)? {
        return Err(ModelError::new(
            "rib profile must define a valid planar face",
        ));
    }
    let normal = unit(session.face_normal(face)?)?;
    if dot(normal, direction).abs() < 1.0 - 1e-9 {
        return Err(ModelError::new(
            "rib direction must be normal to the profile plane",
        ));
    }
    let wall = session.create_prism_from_face(face, scale(direction, thickness))?;
    let wall = if !matches!(closure, ProfileClosure::Closed) {
        session.compose_history(&wall, face)?
    } else {
        wall
    };
    // Centering adds one temporary location-only handle, O(1) extra placement
    // data. Extrusion and fuse cost depend on body/profile topology; no graph
    // scans are added. Translating the wall leaves the source profile intact.
    let wall = match thickness_mode {
        RibThicknessMode::OneSided => wall,
        RibThicknessMode::Centered => {
            let placed = session.translate(&wall, scale(direction, -0.5 * thickness))?;
            session.compose_history(&placed, &wall)?
        }
    };
    if session.subshape_count(&wall, ShapeType::Solid)? != 1
        || !session.is_valid(&wall)?
        || session.volume(&wall)? <= 0.0
    {
        return Err(ModelError::new(
            "rib extrusion must produce one valid solid with positive volume",
        ));
    }
    let before = session.volume(input)?;
    // A fully contained translated wall can leave a few ulps of volume
    // roundoff after the fuse. Do not mistake that noise for added material.
    // Scale the margin by the operands, so it has volume units and does not
    // impose a fixed minimum rib volume on small models.
    let volume_margin = 64.0 * f64::EPSILON * before.abs().max(session.volume(&wall)?);
    let result = session.fuse(input, &wall)?;
    if session.subshape_count(&result, ShapeType::Solid)? != 1
        || !session.is_valid(&result)?
        || session.volume(&result)? - before <= volume_margin
    {
        return Err(ModelError::new(
            "rib must add material and join the input as one valid solid",
        ));
    }
    Ok(session.compose_history(&result, &wall)?)
}

fn temporary_profile_face<'a>(
    session: &'a Session,
    input: &Shape<'_>,
    profile: &Shape<'_>,
    closure: &ProfileClosure,
) -> Result<Option<Shape<'a>>, ModelError> {
    Ok(match closure {
        ProfileClosure::Offset(offset) => Some(session.create_open_profile_face(profile, *offset)?),
        ProfileClosure::ToNext {
            direction,
            maximum_length,
        } => Some(session.create_open_profile_face_to_next(
            profile,
            input,
            *direction,
            *maximum_length,
        )?),
        ProfileClosure::Closed => match session.shape_type(profile)? {
            ShapeType::Wire => Some(session.create_face_from_wire(profile)?),
            ShapeType::Face => None,
            _ => {
                return Err(ModelError::new(
                    "rib profile must be a planar face or closed planar wire",
                ));
            }
        },
    })
}

impl ExecuteOperation for RibOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let RibOperation {
            input,
            profile,
            thickness,
            direction,
            thickness_mode,
            profile_mode,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        execute_rib(
            session,
            shape(shapes, input)?,
            shape(shapes, profile)?,
            scalar(thickness, parameters, Dimension::Length)?,
            vector(direction, parameters, Dimension::Scalar)?,
            *thickness_mode,
            rib_closure(profile_mode, parameters)?,
        )
    }
}

fn rib_closure(
    mode: &RibProfileMode,
    parameters: &HashMap<String, ParameterValue>,
) -> Result<ProfileClosure, ModelError> {
    Ok(match mode {
        RibProfileMode::Closed => ProfileClosure::Closed,
        RibProfileMode::OpenStrip { offset } => {
            ProfileClosure::Offset(vector(offset, parameters, Dimension::Length)?)
        }
        RibProfileMode::OpenToNext {
            direction,
            maximum_length,
        } => ProfileClosure::ToNext {
            direction: vector(direction, parameters, Dimension::Scalar)?,
            maximum_length: scalar(maximum_length, parameters, Dimension::Length)?,
        },
    })
}
