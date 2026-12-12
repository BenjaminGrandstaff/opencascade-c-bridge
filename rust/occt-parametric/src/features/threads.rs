//! Modeled screw threads: an ISO 68-1 basic-profile groove swept along a
//! helix and cut from the input.
use super::*;
use crate::assembly::{add, cross, scale, unit};
use occt_bridge::CurveSegment;

/// Basic profile dimensions for a 60° thread of `pitch` and major diameter.
/// The fundamental triangle height is H = √3/2 · P; the basic thread depth
/// from the major to the minor diameter is 5H/8.
pub(crate) fn basic_depth(pitch: f64) -> f64 {
    5.0 / 8.0 * 3f64.sqrt() / 2.0 * pitch
}

/// The groove a thread removes, in (radius, axial offset) coordinates about
/// the helix start, as a closed trapezoid listed counterclockwise, with its
/// in-material part's area and centroid radius.
///
/// External threads cut from the major radius in to the minor radius: the
/// groove is 7P/8 wide at the major radius (leaving the P/8 crest flat) and
/// P/4 wide at the minor radius (the root flat). Internal threads cut a hole
/// of minor diameter out to the major radius: 3P/4 wide at the minor radius
/// (leaving the P/4 crest flat) and P/8 at the major radius. Each groove
/// overshoots P/16 into free space along its 60° flanks so the cutting tool
/// never shares a face with the part's surface; the overshoot removes no
/// material and keeps the groove narrower than the pitch at its widest
/// (0.95 P outside, 0.82 P inside), so successive turns of the swept tool
/// never overlap each other.
pub(crate) fn groove(major_radius: f64, pitch: f64, internal: bool) -> ([[f64; 2]; 4], f64, f64) {
    let depth = basic_depth(pitch);
    let minor_radius = major_radius - depth;
    let overshoot = pitch / 16.0;
    let flank = 30f64.to_radians().tan();
    // Half-widths at the minor and major radius.
    let (minor_half, major_half) = if internal {
        (3.0 * pitch / 8.0, pitch / 16.0)
    } else {
        (pitch / 8.0, 7.0 * pitch / 16.0)
    };
    // Extend the free-space end of the groove along its flanks.
    let (inner, inner_half, outer, outer_half) = if internal {
        (
            minor_radius - overshoot,
            minor_half + overshoot * flank,
            major_radius,
            major_half,
        )
    } else {
        (
            minor_radius,
            minor_half,
            major_radius + overshoot,
            major_half + overshoot * flank,
        )
    };
    let points = [
        [inner, -inner_half],
        [outer, -outer_half],
        [outer, outer_half],
        [inner, inner_half],
    ];
    // In-material part: the trapezoid between the minor and major radius.
    let (a, b, h) = (2.0 * minor_half, 2.0 * major_half, depth);
    let area = (a + b) / 2.0 * h;
    let centroid = minor_radius + h * (a + 2.0 * b) / (3.0 * (a + b));
    (points, area, centroid)
}

/// A thread on `input` about the axis through `origin`, running `length`
/// along `axis` from `origin`. Turns are length / pitch, at most 10,000.
pub(crate) struct ThreadGeometry {
    pub origin: Vec3,
    pub axis: Vec3,
    pub major_diameter: f64,
    pub pitch: f64,
    pub length: f64,
    pub internal: bool,
    pub left_handed: bool,
    /// Axial length after `length` over which the groove fades out; 0 ends
    /// the groove abruptly. At most 10 pitches.
    pub runout: f64,
}

/// Sweeps the groove along a helix at its centroid radius in binormal mode
/// (a screw motion that keeps the groove in planes through the axis) and
/// cuts it from `input`. Intermediate shapes are released on every path.
/// O(turns) sweep and boolean work.
pub(crate) fn execute_thread<'session>(
    session: &'session Session,
    input: &Shape<'session>,
    thread: ThreadGeometry,
) -> Result<Shape<'session>, ModelError> {
    let groove = thread_groove(session, thread)?;
    Ok(session.cut(input, &groove)?)
}

/// The swept groove solid of a thread, before it is cut from a part.
pub(crate) fn thread_groove(
    session: &Session,
    thread: ThreadGeometry,
) -> Result<Shape<'_>, ModelError> {
    let ThreadGeometry {
        origin,
        axis,
        major_diameter,
        pitch,
        length: run,
        internal,
        left_handed,
        runout,
    } = thread;
    let finite = [major_diameter, pitch, run].iter().all(|v| v.is_finite());
    if !runout.is_finite() || runout < 0.0 || runout > 10.0 * pitch {
        return Err(ModelError::new(
            "thread runout must be between zero and ten pitches",
        ));
    }
    if !finite || major_diameter <= 0.0 || pitch <= 0.0 || run <= 0.0 {
        return Err(ModelError::new(
            "thread needs a positive finite major diameter, pitch and length",
        ));
    }
    let turns = run / pitch;
    if turns + runout / pitch > 10_000.0 {
        return Err(ModelError::new("thread is limited to 10,000 turns"));
    }
    let major_radius = major_diameter / 2.0;
    if basic_depth(pitch) >= 0.8 * major_radius {
        return Err(ModelError::new(
            "thread pitch is too coarse for its diameter: the minor diameter would vanish",
        ));
    }
    let axis = unit(axis)?;
    let seed = if axis.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let radial = unit(cross(cross(axis, seed), axis))?;
    let (points, _, centroid) = groove(major_radius, pitch, internal);
    let place = |[rho, z]: [f64; 2]| {
        Vec3::new(
            origin.x + radial.x * rho + axis.x * z,
            origin.y + radial.y * rho + axis.y * z,
            origin.z + radial.z * rho + axis.z * z,
        )
    };
    let section = session.create_polyline_wire(&points.map(place), true)?;
    let face = session.create_face_from_wire(&section)?;
    let helix = session.create_helix_wire(occt_bridge::HelixOptions {
        origin,
        axis,
        start_direction: radial,
        radius: centroid,
        pitch,
        turns,
        left_handed,
    })?;
    let path = if runout > 0.0 {
        let spiral = runout_spiral(
            session,
            &helix,
            Spiral {
                origin,
                axis,
                radial,
                centroid,
                pitch,
                turns,
                left_handed,
                runout,
                // The groove's material-side edge travels the basic depth to
                // reach free space, plus its P/16 overshoot to clear it.
                shift: if internal { -1.0 } else { 1.0 } * (basic_depth(pitch) + pitch / 16.0),
            },
        )?;
        session.join_wires(&[&helix, &spiral], false)?
    } else {
        helix
    };
    Ok(session.sweep(&face, &path, occt_bridge::SweepOrientation::Binormal(axis))?)
}

struct Spiral {
    origin: Vec3,
    axis: Vec3,
    radial: Vec3,
    centroid: f64,
    pitch: f64,
    turns: f64,
    left_handed: bool,
    runout: f64,
    shift: f64,
}

/// Continues the helix for `runout` along the axis while its radius moves
/// linearly by `shift`, so the swept groove leaves the material and its
/// depth fades to zero. Interpolated through 16 points per turn (at least
/// 4), tangent to the helix at its end. O(runout turns).
fn runout_spiral<'a>(
    session: &'a Session,
    helix: &Shape<'_>,
    spiral: Spiral,
) -> Result<Shape<'a>, ModelError> {
    let Spiral {
        origin,
        axis,
        radial,
        centroid,
        pitch,
        turns,
        left_handed,
        runout,
        shift,
    } = spiral;
    let side = cross(axis, radial);
    let hand = if left_handed { -1.0 } else { 1.0 };
    let at = |turn: f64, radius: f64| {
        let angle = std::f64::consts::TAU * turn * hand;
        add(
            add(origin, scale(axis, pitch * turn)),
            add(
                scale(radial, radius * angle.cos()),
                scale(side, radius * angle.sin()),
            ),
        )
    };
    // The helix has one edge per turn: continue from the edge that ends at
    // the analytic end point, with its native end point and tangent.
    let start = at(turns, centroid);
    let distance = |p: Vec3| {
        ((p.x - start.x).powi(2) + (p.y - start.y).powi(2) + (p.z - start.z).powi(2)).sqrt()
    };
    let (end, tangent) = session
        .subshapes(helix, ShapeType::Edge)?
        .iter()
        .map(|edge| session.curve_end_data(edge).map(|(_, b, _, v)| (b, v)))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .min_by(|a, b| distance(a.0).total_cmp(&distance(b.0)))
        .ok_or_else(|| ModelError::new("thread helix has no edges"))?;
    let gap = distance(end);
    if gap > 1e-6 * centroid.max(1.0) {
        return Err(ModelError::new(format!(
            "thread runout does not continue the helix ({gap:e} mm apart)"
        )));
    }
    let runout_turns = runout / pitch;
    let samples = ((16.0 * runout_turns).ceil() as usize).max(4);
    let points = std::iter::once(end)
        .chain((1..=samples).map(|k| {
            let t = k as f64 / samples as f64;
            at(turns + runout_turns * t, centroid + shift * t)
        }))
        .collect::<Vec<_>>();
    Ok(session.create_curve_wire(
        &[CurveSegment::Spline {
            points,
            start_tangent: Some(tangent),
            end_tangent: None,
            periodic: false,
        }],
        false,
    )?)
}

impl ExecuteOperation for ThreadOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let ThreadOperation {
            input,
            origin,
            axis,
            major_diameter,
            pitch,
            length,
            internal,
            left_handed,
            runout,
            unified,
        } = self;
        let Execution {
            session,
            parameters,
            shapes,
            ..
        } = *execution;
        let major_diameter = scalar(major_diameter, parameters, Dimension::Length)?;
        let pitch = scalar(pitch, parameters, Dimension::Length)?;
        if let Some(unified) = unified {
            let standard = unified.thread(major_diameter, pitch, *internal)?;
            let engagement = unified
                .length_of_engagement
                .as_ref()
                .map(|e| scalar(e, parameters, Dimension::Length))
                .transpose()?;
            unified.check_strength(&standard, engagement)?;
        }
        execute_thread(
            session,
            shape(shapes, input)?,
            ThreadGeometry {
                origin: vector(origin, parameters, Dimension::Length)?,
                axis: vector(axis, parameters, Dimension::Scalar)?,
                major_diameter,
                pitch,
                length: scalar(length, parameters, Dimension::Length)?,
                internal: *internal,
                left_handed: *left_handed,
                runout: runout
                    .as_ref()
                    .map(|r| scalar(r, parameters, Dimension::Length))
                    .transpose()?
                    .unwrap_or(0.0),
            },
        )
    }
}
