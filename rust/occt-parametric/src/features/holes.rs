//! Cylindrical hole construction using the existing cylinder and boolean APIs.

use super::*;
use crate::assembly::{add, dot, scale, subtract, unit};
use occt_bridge::WireSegment;

pub(super) struct HoleSpec<'a> {
    pub position: &'a VectorExpr,
    pub axis: &'a VectorExpr,
    pub diameter: &'a ScalarExpr,
    pub extent: &'a HoleExtent,
    pub bottom: &'a HoleBottom,
    pub finish: &'a HoleFinish,
    pub thread: Option<&'a ThreadSpecification>,
}

pub(super) fn execute_hole<'session>(
    session: &'session Session,
    input: &Shape<'_>,
    parameters: &HashMap<String, ParameterValue>,
    spec: HoleSpec<'_>,
    shapes: &HashMap<String, Shape<'session>>,
    definitions: &Features<'_>,
) -> Result<Shape<'session>, ModelError> {
    let HoleSpec {
        position,
        axis,
        diameter,
        extent,
        bottom,
        finish,
        thread,
    } = spec;
    if session.subshape_count(input, ShapeType::Solid)? != 1 || !session.is_valid(input)? {
        return Err(ModelError::new("hole input must contain one valid solid"));
    }
    let position = vector(position, parameters, Dimension::Length)?;
    let axis = unit(vector(axis, parameters, Dimension::Scalar)?)?;
    let diameter = scalar(diameter, parameters, Dimension::Length)?;
    if diameter <= 0.0 {
        return Err(ModelError::new("hole diameter must be positive"));
    }
    if let Some(thread) = thread {
        validate_thread(thread, diameter, parameters)?;
    }
    let radius = diameter / 2.0;
    let limit = geometry_limit(
        session,
        input,
        position,
        axis,
        radius,
        extent,
        parameters,
        shapes,
        definitions,
    )?;
    let (start, depth) = match extent {
        HoleExtent::Blind { depth } => (position, scalar(depth, parameters, Dimension::Length)?),
        HoleExtent::ThroughAll => through_span(session, input, position, axis, radius)?,
        HoleExtent::UpToFace { .. } | HoleExtent::UpToNext => (position, 0.0),
    };
    if limit.is_none() && (!depth.is_finite() || depth <= 0.0) {
        return Err(ModelError::new("hole depth must be finite and positive"));
    }
    // Plan any modeled thread before building tools, so invalid sizes fail
    // without native work.
    let modeled = match thread {
        Some(t) if t.modeled.is_some() => Some(modeled_thread(
            t, extent, start, axis, depth, diameter, parameters,
        )?),
        _ => None,
    };
    let (tool, limiting_face) = if let Some(limit) = limit {
        (limit.solid, Some(limit.limiting_face))
    } else {
        (session.create_cylinder(start, axis, radius, depth)?, None)
    };
    let tool = if let HoleBottom::DrillPoint { angle_radians } = bottom {
        if !matches!(extent, HoleExtent::Blind { .. }) {
            return Err(ModelError::new("a drill point requires a blind hole"));
        }
        let angle = scalar(angle_radians, parameters, Dimension::Scalar)?;
        if angle <= 0.0 || angle >= std::f64::consts::PI {
            return Err(ModelError::new(
                "drill point included angle must be between zero and pi radians",
            ));
        }
        let tip_depth = radius / (angle / 2.0).tan();
        if !tip_depth.is_finite() || tip_depth <= 0.0 {
            return Err(ModelError::new(
                "drill point depth must be finite and positive",
            ));
        }
        let tip =
            session.create_cone(add(start, scale(axis, depth)), axis, radius, 0.0, tip_depth)?;
        let tip_volume = session.volume(&tip)?;
        let inside_volume = session.overlap_volume(input, &tip)?;
        if !tip_volume.is_finite() || !inside_volume.is_finite() || tip_volume <= 0.0 {
            return Err(ModelError::new(
                "drill point must have finite positive volume",
            ));
        }
        if (tip_volume - inside_volume).abs() > tip_volume * 1e-9 {
            return Err(ModelError::new(
                "blind drill point breaks out of the input material",
            ));
        }
        session.fuse(&tool, &tip)?
    } else {
        tool
    };
    let recess = match finish {
        HoleFinish::Plain => None,
        HoleFinish::Counterbore {
            diameter,
            depth: recess_depth,
            relief,
        } => {
            let recess_radius = scalar(diameter, parameters, Dimension::Length)? / 2.0;
            let recess_depth = scalar(recess_depth, parameters, Dimension::Length)?;
            check_recess(radius, recess_radius, recess_depth, extent, depth)?;
            let relief_radius = relief
                .as_ref()
                .map(|relief| scalar(relief, parameters, Dimension::Length))
                .transpose()?
                .map(|diameter| diameter / 2.0);
            match relief_radius {
                // A relief no wider than the bore is already cleared by it.
                Some(relief_radius) if relief_radius > radius => {
                    // 60° included: the cone narrows by tan 30° per unit depth.
                    let relief_depth =
                        (relief_radius - radius) / (std::f64::consts::PI / 6.0).tan();
                    if relief_radius >= recess_radius {
                        return Err(ModelError::new(
                            "counterbore relief must be narrower than the counterbore",
                        ));
                    }
                    if matches!(extent, HoleExtent::Blind { .. })
                        && recess_depth + relief_depth >= depth
                    {
                        return Err(ModelError::new(
                            "counterbore relief must end above the blind bore's bottom",
                        ));
                    }
                    // One revolved profile, wall to floor to 60° flank, so
                    // no boolean joins the counterbore and the cone.
                    let radial = perpendicular(axis);
                    let at =
                        |rho: f64, z: f64| add(position, add(scale(radial, rho), scale(axis, z)));
                    let bottom = recess_depth + relief_depth;
                    let points = [
                        at(0.0, 0.0),
                        at(recess_radius, 0.0),
                        at(recess_radius, recess_depth),
                        at(relief_radius, recess_depth),
                        at(radius, bottom),
                        at(0.0, bottom),
                    ];
                    let segments: Vec<WireSegment> = (0..points.len())
                        .map(|i| WireSegment::Line {
                            start: points[i],
                            end: points[(i + 1) % points.len()],
                        })
                        .collect();
                    let wire = session.create_segment_wire(&segments, true)?;
                    let face = session.create_face_from_wire(&wire)?;
                    Some(session.create_revolve_from_face(
                        &face,
                        position,
                        axis,
                        std::f64::consts::TAU,
                    )?)
                }
                Some(relief_radius) if !(relief_radius.is_finite() && relief_radius > 0.0) => {
                    return Err(ModelError::new(
                        "counterbore relief diameter must be a positive finite length",
                    ));
                }
                _ => Some(session.create_cylinder(position, axis, recess_radius, recess_depth)?),
            }
        }
        HoleFinish::Countersink {
            diameter,
            angle_radians,
        } => {
            let recess_radius = scalar(diameter, parameters, Dimension::Length)? / 2.0;
            let angle = scalar(angle_radians, parameters, Dimension::Scalar)?;
            if angle <= 0.0 || angle >= std::f64::consts::PI {
                return Err(ModelError::new(
                    "countersink included angle must be between zero and pi radians",
                ));
            }
            let recess_depth = (recess_radius - radius) / (angle / 2.0).tan();
            check_recess(radius, recess_radius, recess_depth, extent, depth)?;
            Some(session.create_cone(position, axis, recess_radius, radius, recess_depth)?)
        }
    };
    // Fuse overlapping cutters so validation never sees an overlapping-solid
    // compound. One cut records history directly from the original input.
    let tool = if let Some(recess) = recess {
        if let Some(face) = &limiting_face {
            // A connected entry recess contains the bore's cross-section at
            // every depth. Reaching/passing the selected bounded face therefore
            // creates a surface contact, even when that face lies wholly inside
            // the recess. A wider shallow recess need not fit its footprint.
            if session.distance(&recess, face)?.distance <= 1e-7 {
                return Err(ModelError::new(
                    "hole entry recess reaches or extends beyond its limiting face",
                ));
            }
        }
        session.fuse(&tool, &recess)?
    } else {
        tool
    };
    // The thread groove joins the cutter so a single cut keeps face history
    // from the original input.
    let tool = if let Some(geometry) = modeled {
        let groove = super::threads::thread_groove(session, geometry)?;
        session.fuse(&tool, &groove)?
    } else {
        tool
    };
    let volume_before = session.volume(input)?;
    let result = session.cut(input, &tool)?;
    validate_hole_result(session, &result, volume_before)?;
    // The cut retains history; dropping the cylindrical tool releases only its
    // temporary handle. Preserve the kernel's result wrapper rather than
    // extracting a solid subshape, which would discard the recorded history.
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn geometry_limit<'a>(
    session: &'a Session,
    input: &Shape<'_>,
    position: Vec3,
    axis: Vec3,
    radius: f64,
    extent: &HoleExtent,
    parameters: &HashMap<String, ParameterValue>,
    shapes: &HashMap<String, Shape<'a>>,
    definitions: &Features<'_>,
) -> Result<Option<extrusions::Candidate<'a>>, ModelError> {
    if !matches!(extent, HoleExtent::UpToFace { .. } | HoleExtent::UpToNext) {
        return Ok(None);
    }
    let wire = session.create_circle_wire(position, axis, radius)?;
    let profile = session.create_face_from_wire(&wire)?;
    match extent {
        HoleExtent::UpToFace { face } => {
            let faces =
                resolve_face_selector(session, input, face, parameters, shapes, definitions)?;
            if faces.len() != 1 {
                return Err(ModelError::new(
                    "up-to-face hole must select exactly one limiting face",
                ));
            }
            Ok(Some(extrusions::to_face(
                session, &profile, &faces[0], axis,
            )?))
        }
        HoleExtent::UpToNext => Ok(Some(extrusions::to_next(session, &profile, input, axis)?)),
        _ => unreachable!(),
    }
}
pub trait PartInstanceHoles {
    /// Exact centre-ray witness of a geometric hole limit, for a result generated
    /// from this instance's current definition/parameters. None for numeric or
    /// through-all extents. Returned measurements create no retained handles.
    fn hole_limit_measurement<'a>(
        &self,
        session: &'a Session,
        generated: &GeneratedResult<'a>,
        output: &str,
    ) -> Result<Option<occt_bridge::DistanceResult>, ModelError>;
}

impl PartInstanceHoles for PartInstance<'_> {
    fn hole_limit_measurement<'a>(
        &self,
        session: &'a Session,
        generated: &GeneratedResult<'a>,
        output: &str,
    ) -> Result<Option<occt_bridge::DistanceResult>, ModelError> {
        let operation = &self
            .definition
            .features
            .iter()
            .find(|f| f.id == output)
            .ok_or_else(|| ModelError::new("unknown hole feature"))?
            .operation;
        let FeatureOperation::Hole(HoleOperation {
            input,
            position,
            axis,
            diameter,
            extent,
            ..
        }) = operation
        else {
            return Err(ModelError::new(
                "hole limit measurement requires a hole feature",
            ));
        };
        if !matches!(extent, HoleExtent::UpToFace { .. } | HoleExtent::UpToNext) {
            return Ok(None);
        }
        if generated.shape(output).is_none() {
            return Err(ModelError::new("unknown generated hole output"));
        }
        let parameters = self.resolved_parameters()?;
        let position = vector(position, &parameters, Dimension::Length)?;
        let axis = unit(vector(axis, &parameters, Dimension::Scalar)?)?;
        let radius = scalar(diameter, &parameters, Dimension::Length)? / 2.0;
        let Some(limit) = geometry_limit(
            session,
            shape(&generated.shapes, input)?,
            position,
            axis,
            radius,
            extent,
            &parameters,
            &generated.shapes,
            &Features::new(self.definition),
        )?
        else {
            return Ok(None);
        };
        let b = session.bounds(&limit.solid)?;
        let span = (b.max.x - b.min.x).hypot((b.max.y - b.min.y).hypot(b.max.z - b.min.z)) + 1.0;
        let (end, distance) = session
            .ray_first_hit(&limit.solid, position, axis, span)?
            .ok_or_else(|| ModelError::new("hole limit has no forward centre-ray witness"))?;
        Ok(Some(occt_bridge::DistanceResult {
            distance,
            first: position,
            second: end,
        }))
    }
}

fn check_recess(
    radius: f64,
    recess_radius: f64,
    recess_depth: f64,
    extent: &HoleExtent,
    bore_depth: f64,
) -> Result<(), ModelError> {
    if recess_radius <= radius {
        return Err(ModelError::new(
            "hole recess diameter must exceed bore diameter",
        ));
    }
    if !recess_depth.is_finite() || recess_depth <= 0.0 {
        return Err(ModelError::new(
            "hole recess depth must be finite and positive",
        ));
    }
    if matches!(extent, HoleExtent::Blind { .. }) && recess_depth >= bore_depth {
        return Err(ModelError::new(
            "hole recess must be shallower than blind bore depth",
        ));
    }
    Ok(())
}

fn through_span(
    session: &Session,
    input: &Shape<'_>,
    position: Vec3,
    axis: Vec3,
    radius: f64,
) -> Result<(Vec3, f64), ModelError> {
    let bounds = session.exact_bounds(input)?;
    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    for x in [bounds.min.x, bounds.max.x] {
        for y in [bounds.min.y, bounds.max.y] {
            for z in [bounds.min.z, bounds.max.z] {
                let projection = dot(subtract(Vec3::new(x, y, z), position), axis);
                minimum = minimum.min(projection);
                maximum = maximum.max(projection);
            }
        }
    }
    // Extend beyond both bounds to avoid coincident caps. Padding scales with
    // the part's projected span/radius and has a 1e-6 mm minimum.
    let padding = (maximum - minimum).max(radius).max(1.0) * 1e-6;
    Ok((
        add(position, scale(axis, minimum - padding)),
        maximum - minimum + 2.0 * padding,
    ))
}

/// Geometry of a modeled internal thread from the hole entry. Through holes
/// may thread their whole span; blind holes stop half a pitch above the bore
/// bottom so the groove (at most ~0.41 P either side of its helix) never cuts
/// below it. A drill point lies beyond the bore depth and is unaffected.
#[allow(clippy::too_many_arguments)]
fn modeled_thread(
    thread: &ThreadSpecification,
    extent: &HoleExtent,
    start: Vec3,
    axis: Vec3,
    depth: f64,
    diameter: f64,
    parameters: &HashMap<String, ParameterValue>,
) -> Result<super::threads::ThreadGeometry, ModelError> {
    let usable = |pitch: f64| match extent {
        HoleExtent::Blind { .. } => Ok(depth - pitch / 2.0),
        HoleExtent::ThroughAll => Ok(depth),
        _ => Err(ModelError::new(
            "a modeled thread needs a blind or through-all hole",
        )),
    };
    let nominal = scalar(&thread.nominal_diameter, parameters, Dimension::Length)?;
    let pitch = scalar(&thread.pitch, parameters, Dimension::Length)?;
    let usable = usable(pitch)?;
    let minor = nominal - 2.0 * super::threads::basic_depth(pitch);
    if diameter < minor - 1e-9 {
        return Err(ModelError::new(format!(
            "a modeled internal thread needs a bore of at least the basic minor diameter ({minor:.3} mm)"
        )));
    }
    let length = match thread.modeled.as_ref().and_then(|m| m.length.as_ref()) {
        Some(length) => scalar(length, parameters, Dimension::Length)?,
        None => usable,
    };
    let runout = match thread.modeled.as_ref().and_then(|m| m.runout.as_ref()) {
        Some(runout) => scalar(runout, parameters, Dimension::Length)?,
        None => 0.0,
    };
    if !runout.is_finite() || runout < 0.0 {
        return Err(ModelError::new(
            "modeled thread runout must not be negative",
        ));
    }
    // A through hole's runout may continue past the exit into free space.
    let fits = match extent {
        HoleExtent::Blind { .. } => length + runout <= usable + 1e-9,
        _ => length <= usable + 1e-9,
    };
    if !length.is_finite() || length <= 0.0 || !fits {
        return Err(ModelError::new(format!(
            "modeled thread length must be positive and, with any runout, at most \
             {usable:.3} mm (the bore, less half a pitch above a blind bottom)"
        )));
    }
    Ok(super::threads::ThreadGeometry {
        origin: start,
        axis,
        major_diameter: nominal,
        pitch,
        length,
        internal: true,
        left_handed: thread.handedness == ThreadHandedness::Left,
        runout,
    })
}

fn validate_thread(
    thread: &ThreadSpecification,
    diameter: f64,
    parameters: &HashMap<String, ParameterValue>,
) -> Result<(), ModelError> {
    if thread.designation.trim().is_empty() {
        return Err(ModelError::new("thread designation must not be blank"));
    }
    let nominal = scalar(&thread.nominal_diameter, parameters, Dimension::Length)?;
    let pitch = scalar(&thread.pitch, parameters, Dimension::Length)?;
    if nominal <= diameter {
        return Err(ModelError::new(
            "thread nominal diameter must exceed bore diameter",
        ));
    }
    if pitch <= 0.0 {
        return Err(ModelError::new("thread pitch must be positive"));
    }
    if let Some(unified) = &thread.unified {
        let standard = unified.thread(nominal, pitch, true)?;
        let mut designation = standard.designation();
        if thread.handedness == ThreadHandedness::Left {
            designation.push_str("-LH");
        }
        if thread.designation != designation {
            return Err(ModelError::new(format!(
                "thread designation '{}' must be the standard '{designation}'",
                thread.designation
            )));
        }
        // The drilled bore is the internal thread's minor diameter.
        let engagement = unified
            .length_of_engagement
            .as_ref()
            .map(|length| scalar(length, parameters, Dimension::Length).map(|mm| mm / 25.4))
            .transpose()?;
        unified.check_strength(&standard, engagement.map(|inches| inches * 25.4))?;
        let limits = standard.limits(engagement)?;
        if let Some([minimum, maximum]) = limits.minor_in {
            let bore = diameter / 25.4;
            if bore < minimum - 1e-9 || bore > maximum + 1e-9 {
                return Err(ModelError::new(format!(
                    "a {designation} bore must be {minimum:.4}-{maximum:.4} in (its minor diameter), not {bore:.4} in"
                )));
            }
        }
    }
    Ok(())
}

fn validate_hole_result(
    session: &Session,
    result: &Shape<'_>,
    volume_before: f64,
) -> Result<(), ModelError> {
    let volume_after = session.volume(result)?;
    if session.subshape_count(result, ShapeType::Solid)? != 1
        || !session.is_valid(result)?
        || volume_after <= 0.0
    {
        return Err(ModelError::new(
            "hole must leave one valid solid with positive volume",
        ));
    }
    if volume_after >= volume_before {
        return Err(ModelError::new(
            "hole does not remove material from its input",
        ));
    }
    Ok(())
}

/// A unit vector perpendicular to the unit vector `axis`.
fn perpendicular(axis: Vec3) -> Vec3 {
    let helper = if axis.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    unit(subtract(helper, scale(axis, dot(helper, axis)))).expect("helper is not along axis")
}

impl ExecuteOperation for HoleOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let HoleOperation {
            input,
            position,
            axis,
            diameter,
            extent,
            bottom,
            finish,
            thread,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            shapes,
            ..
        } = *execution;
        execute_hole(
            session,
            shape(shapes, input)?,
            parameters,
            HoleSpec {
                position,
                axis,
                diameter,
                extent,
                bottom,
                finish,
                thread: thread.as_deref(),
            },
            shapes,
            definitions,
        )
        .map_err(|error| error.context(&format!("hole input '{input}'")))
    }
}
