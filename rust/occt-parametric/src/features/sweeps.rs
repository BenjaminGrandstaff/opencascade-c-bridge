//! Sweeps, plain or with a twist, scale, guide or sections (schema 175).
//! Holed planar profiles sweep every wire with the same native transport,
//! twist, scale and guide.
use super::*;

/// A plain sweep keeps the original native path; anything more uses the
/// advanced pipe shell.
fn sweep_one<'a>(
    session: &'a Session,
    profile: &Shape<'_>,
    path: &Shape<'_>,
    options: &occt_bridge::SweepOptions<'_, '_>,
) -> Result<Shape<'a>, ModelError> {
    let plain = options.twist_radians == 0.0
        && options.end_scale == 1.0
        && options.guide.is_none()
        && options.sections.is_empty();
    Ok(if plain {
        session.sweep(profile, path, options.orientation)?
    } else {
        session.sweep_advanced(profile, path, options)?
    })
}

pub(super) fn execute<'a>(
    session: &'a Session,
    profile: &Shape<'_>,
    path: &Shape<'_>,
    options: &occt_bridge::SweepOptions<'_, '_>,
) -> Result<Shape<'a>, ModelError> {
    if session.shape_type(profile)? != ShapeType::Face
        || session.subshape_count(profile, ShapeType::Wire)? <= 1
    {
        return sweep_one(session, profile, path, options);
    }
    if !options.sections.is_empty() {
        return Err(ModelError::new(
            "a sweep with sections needs profiles with one boundary",
        ));
    }
    if !session.face_is_planar(profile)? || !session.is_valid(profile)? {
        return Err(ModelError::new(
            "holed sweep profile must be one valid planar face",
        ));
    }
    let wires = session.subshapes(profile, ShapeType::Wire)?;
    if wires.len() > 101 {
        return Err(ModelError::new(
            "hollow sweep supports at most 100 inner boundaries",
        ));
    }
    let mut sections = Vec::new();
    for wire in wires {
        let face = session.create_face_from_wire(&wire)?;
        let area = session.surface_area(&face)?;
        if !session.is_valid(&face)? || !(area.is_finite() && area > 0.0) {
            return Err(ModelError::new(
                "sweep boundary must define a valid planar region",
            ));
        }
        sections.push((wire, area));
    }
    let outer_index = sections
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.1.total_cmp(&b.1))
        .expect("face has multiple wires")
        .0;
    let outer = sweep_one(session, &sections[outer_index].0, path, options)?;
    let mut inners = Vec::new();
    for (index, (wire, _)) in sections.iter().enumerate() {
        if index != outer_index {
            inners.push(sweep_one(session, wire, path, options)?);
        }
    }
    super::hollow::subtract(session, &outer, &inners)
}

impl ExecuteOperation for SweepOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let SweepOperation {
            profile,
            path,
            orientation,
            twist,
            scale,
            guide,
            sections,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        let law = |law: SweepLaw| match law {
            SweepLaw::Linear => occt_bridge::SweepLaw::Linear,
            SweepLaw::Smooth => occt_bridge::SweepLaw::Smooth,
        };
        let sections = sections
            .iter()
            .map(|section| {
                Ok((
                    shape(shapes, &section.profile)?,
                    scalar(&section.position, parameters, Dimension::Scalar)?,
                ))
            })
            .collect::<Result<Vec<_>, ModelError>>()?;
        let guide = guide
            .as_ref()
            .map(|guide| {
                Ok::<_, ModelError>(occt_bridge::SweepGuide {
                    path: shape(shapes, &guide.input)?,
                    scales: guide.scales,
                })
            })
            .transpose()?;
        let (twist_radians, twist_law) = match twist {
            Some(twist) => (
                scalar(&twist.angle_radians, parameters, Dimension::Scalar)?,
                law(twist.law),
            ),
            None => (0.0, occt_bridge::SweepLaw::Linear),
        };
        let (end_scale, scale_law) = match scale {
            Some(scale) => (
                scalar(&scale.end, parameters, Dimension::Scalar)?,
                law(scale.law),
            ),
            None => (1.0, occt_bridge::SweepLaw::Linear),
        };
        let orientation = match orientation {
            SweepOrientation::CorrectedFrenet => occt_bridge::SweepOrientation::CorrectedFrenet,
            SweepOrientation::Frenet => occt_bridge::SweepOrientation::Frenet,
            SweepOrientation::Binormal { direction } => occt_bridge::SweepOrientation::Binormal(
                vector(direction, parameters, Dimension::Scalar)?,
            ),
            SweepOrientation::Fixed => occt_bridge::SweepOrientation::Fixed,
        };
        execute(
            session,
            shape(shapes, profile)?,
            shape(shapes, path)?,
            &occt_bridge::SweepOptions {
                orientation,
                twist_radians,
                twist_law,
                end_scale,
                scale_law,
                guide,
                sections: &sections,
            },
        )
    }
}
