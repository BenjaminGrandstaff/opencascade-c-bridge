//! One annotation per sketch constraint: its symbol and label, where the
//! viewer draws it, the parameters that move it, and how well it solved.

use super::*;

pub(super) fn push_constraints(
    annotations: &mut Vec<Value>,
    ix: &SceneIndex,
    contacts: &Contacts,
    checks: &[SketchConstraintCheck],
) -> Result<(), Failure> {
    for (index, constraint) in ix.sketch.constraints.iter().enumerate() {
        annotations.push(annotation(ix, contacts, checks, index, constraint)?);
    }
    Ok(())
}

fn annotation(
    ix: &SceneIndex,
    contacts: &Contacts,
    checks: &[SketchConstraintCheck],
    index: usize,
    constraint: &SketchConstraint,
) -> Result<Value, Failure> {
    let Summary {
        symbol,
        targets,
        anchor_ids,
        value,
    } = summary(ix, constraint);
    let anchors = anchors(ix, contacts, index, constraint, &targets, &anchor_ids)?;
    let angular_arc = angular_arc(ix, constraint);
    let check = &checks[index];
    let status = if check.by_construction {
        AnnotationStatus::Constructed
    } else if check.satisfied {
        AnnotationStatus::Passed
    } else {
        AnnotationStatus::Failed
    };
    let label = label(ix, constraint, symbol, value)?;
    let parameters = linked_parameters(ix, constraint, value);
    let crossing_window = crossing_window(ix, constraint)?;
    Ok(Annotation {
        id: format!("constraint-{index}"),
        label,
        kind: if value.is_some() {
            AnnotationKind::Dimension
        } else {
            AnnotationKind::Constraint
        },
        status,
        targets,
        parameters,
        anchors: json!(anchors),
        detail: json!({
            "constraint_index": index,
            "constraint": constraint,
            "angular_arc": angular_arc,
            "crossing_window": crossing_window,
            "max_residual": check.max_residual,
            "by_construction": check.by_construction,
            "tolerance": 1e-9,
            "residual_unit": residual_unit(constraint),
            "contact_residuals": contact_residuals(contacts, index),
        }),
    }
    .into())
}

/// How a constraint is labelled and drawn before solving.
struct Summary<'c> {
    /// Short symbol, such as "∥", "R" or "T SPLINE".
    symbol: &'static str,
    /// Entities the annotation highlights.
    targets: Vec<String>,
    /// Points the label is anchored to; empty means the targets' lines.
    anchor_ids: Vec<String>,
    /// The driving value of a dimension; `None` for a geometric constraint.
    value: Option<&'c ScalarExpr>,
}

fn summary<'c>(ix: &SceneIndex, constraint: &'c SketchConstraint) -> Summary<'c> {
    let (symbol, targets, anchor_ids, value) = match constraint {
        SketchConstraint::Angle {
            first,
            second,
            value,
        } => (
            "∠",
            vec![first.clone(), second.clone()],
            vec![],
            Some(value),
        ),
        SketchConstraint::Radius { curve, value } | SketchConstraint::Diameter { curve, value } => {
            let (center, rim) = ix.circular_refs[curve.as_str()];
            (
                if matches!(constraint, SketchConstraint::Radius { .. }) {
                    "R"
                } else {
                    "Ø"
                },
                vec![curve.clone()],
                vec![center.to_owned(), rim.to_owned()],
                Some(value),
            )
        }
        SketchConstraint::Symmetric {
            first,
            second,
            axis,
        } => (
            "SYM",
            vec![first.clone(), second.clone(), axis.clone()],
            vec![first.clone(), second.clone()],
            None,
        ),
        SketchConstraint::PointOnCurve { point, curve } => (
            "ON",
            vec![point.clone(), curve.clone()],
            vec![point.clone()],
            None,
        ),
        SketchConstraint::Horizontal { line } => ("H", vec![line.clone()], vec![], None),
        SketchConstraint::Vertical { line } => ("V", vec![line.clone()], vec![], None),
        SketchConstraint::Parallel { first, second } => {
            ("∥", vec![first.clone(), second.clone()], vec![], None)
        }
        SketchConstraint::Perpendicular { first, second } => {
            ("⊥", vec![first.clone(), second.clone()], vec![], None)
        }
        SketchConstraint::EqualRadius { first, second } => (
            "=R",
            vec![first.clone(), second.clone()],
            vec![
                ix.circular_refs[first.as_str()].0.to_owned(),
                ix.circular_refs[second.as_str()].0.to_owned(),
            ],
            None,
        ),
        SketchConstraint::Concentric { first, second } => (
            "CONC",
            vec![first.clone(), second.clone()],
            vec![
                ix.centers[first.as_str()].to_owned(),
                ix.centers[second.as_str()].to_owned(),
            ],
            None,
        ),
        SketchConstraint::CrossingPoint {
            point,
            first,
            second,
            ..
        } => (
            "SELECTED CROSSING",
            vec![point.clone(), first.clone(), second.clone()],
            vec![point.clone()],
            None,
        ),
        SketchConstraint::SplinePoint { point, spline, .. } => (
            "SPLINE POINT",
            vec![point.clone(), spline.clone()],
            vec![point.clone()],
            None,
        ),
        SketchConstraint::WeightedPoint { point, terms } => (
            "WEIGHTED",
            std::iter::once(point.clone())
                .chain(terms.iter().map(|t| t.point.clone()))
                .collect(),
            vec![point.clone()],
            None,
        ),
        SketchConstraint::Midpoint { point, line } => (
            "MID",
            vec![point.clone(), line.clone()],
            vec![point.clone()],
            None,
        ),
        SketchConstraint::PointLineDistance { point, line, value } => (
            "⊥",
            vec![point.clone(), line.clone()],
            vec![point.clone()],
            Some(value),
        ),
        SketchConstraint::SplineSplineTangent {
            first,
            second,
            point,
        } => tangent("T SPLINES", first, second, point),
        SketchConstraint::EllipseEllipseTangent {
            first,
            second,
            point,
        } => tangent("T ELLIPSES", first, second, point),
        SketchConstraint::SplineEllipseTangent {
            spline,
            ellipse,
            point,
        } => tangent("T SPLINE ELLIPSE", spline, ellipse, point),
        SketchConstraint::SplineCircleTangent {
            spline,
            circle,
            point,
        } => tangent("T SPLINE CIRCLE", spline, circle, point),
        SketchConstraint::EllipseCircleTangent {
            ellipse,
            circle,
            point,
        } => tangent("T ELLIPSE CIRCLE", ellipse, circle, point),
        SketchConstraint::LineSplineTangent {
            line,
            spline,
            point,
        } => tangent("T SPLINE", line, spline, point),
        SketchConstraint::LineEllipseTangent {
            line,
            ellipse,
            side,
        } => (
            side_symbol(side),
            vec![line.clone(), ellipse.clone()],
            vec![ix.centers[ellipse.as_str()].to_owned()],
            None,
        ),
        SketchConstraint::LineCircleTangent { line, circle, side } => (
            side_symbol(side),
            vec![line.clone(), circle.clone()],
            vec![ix.circular_refs[circle.as_str()].0.to_owned()],
            None,
        ),
        SketchConstraint::CircleCircleTangent {
            first,
            second,
            mode,
        } => (
            match mode {
                SketchCircleTangency::External => "T EXT",
                SketchCircleTangency::Internal => "T INT",
            },
            vec![first.clone(), second.clone()],
            vec![
                ix.circular_refs[first.as_str()].0.to_owned(),
                ix.circular_refs[second.as_str()].0.to_owned(),
            ],
            None,
        ),
        SketchConstraint::EqualLength { first, second } => {
            ("=", vec![first.clone(), second.clone()], vec![], None)
        }
        SketchConstraint::Coincident { first, second } => (
            "≡",
            vec![first.clone(), second.clone()],
            vec![first.clone(), second.clone()],
            None,
        ),
        SketchConstraint::Tangent {
            first,
            second,
            point,
        } => tangent("T", first, second, point),
        SketchConstraint::Distance {
            first,
            second,
            value,
        } => (
            "distance",
            vec![first.clone(), second.clone()],
            vec![first.clone(), second.clone()],
            Some(value),
        ),
        SketchConstraint::HorizontalDistance {
            first,
            second,
            value,
        } => (
            "↔",
            vec![first.clone(), second.clone()],
            vec![first.clone(), second.clone()],
            Some(value),
        ),
        SketchConstraint::VerticalDistance {
            first,
            second,
            value,
        } => (
            "↕",
            vec![first.clone(), second.clone()],
            vec![first.clone(), second.clone()],
            Some(value),
        ),
        SketchConstraint::LineAngle { line, value } => {
            ("∠x", vec![line.clone()], vec![], Some(value))
        }
        SketchConstraint::ArcAngle { arc, value } => (
            "∠arc",
            vec![arc.clone()],
            ix.curve_anchor(arc).into_iter().collect(),
            Some(value),
        ),
        SketchConstraint::CurveLength { curve, value } => (
            "length",
            vec![curve.clone()],
            ix.curve_anchor(curve).into_iter().collect(),
            Some(value),
        ),
        SketchConstraint::EqualCurveLength { first, second } => (
            "= length",
            vec![first.clone(), second.clone()],
            [first, second]
                .into_iter()
                .filter_map(|c| ix.curve_anchor(c))
                .collect(),
            None,
        ),
        SketchConstraint::CurvatureContinuous {
            first,
            second,
            point,
        } => tangent("G2", first, second, point),
        SketchConstraint::Collinear { first, second } => (
            "collinear",
            vec![first.clone(), second.clone()],
            vec![],
            None,
        ),
        SketchConstraint::Coradial { first, second } => (
            "◎=",
            vec![first.clone(), second.clone()],
            vec![ix.centers[first.as_str()].to_owned()],
            None,
        ),
    };
    Summary {
        symbol,
        targets,
        anchor_ids,
        value,
    }
}

/// A two-curve contact at a named point: both curves and the point are
/// highlighted, and the label sits at the point.
fn tangent<'c>(
    symbol: &'static str,
    first: &str,
    second: &str,
    point: &str,
) -> (
    &'static str,
    Vec<String>,
    Vec<String>,
    Option<&'c ScalarExpr>,
) {
    (
        symbol,
        vec![first.to_owned(), second.to_owned(), point.to_owned()],
        vec![point.to_owned()],
        None,
    )
}

fn side_symbol(side: &SketchLineSide) -> &'static str {
    match side {
        SketchLineSide::Left => "T LEFT",
        SketchLineSide::Right => "T RIGHT",
    }
}

/// Where the viewer draws the constraint: its anchor points, or the
/// midpoints of its target lines, then refined to the measured segment or
/// solved contact points.
fn anchors(
    ix: &SceneIndex,
    contacts: &Contacts,
    index: usize,
    constraint: &SketchConstraint,
    targets: &[String],
    anchor_ids: &[String],
) -> Result<Vec<Point>, Failure> {
    let mut anchors = if !anchor_ids.is_empty() {
        anchor_ids.iter().map(|id| ix.point(id)).collect::<Vec<_>>()
    } else {
        targets
            .iter()
            .filter_map(|id| ix.lines.get(id.as_str()))
            .map(|l| ix.line_midpoint(l))
            .collect()
    };
    match constraint {
        SketchConstraint::Midpoint { line, .. } => {
            let l = ix.lines[line.as_str()];
            let a = ix.point(&l.start);
            let b = ix.point(&l.end);
            anchors.push([a[0] * 0.5 + b[0] * 0.5, a[1] * 0.5 + b[1] * 0.5, 0.0]);
        }
        SketchConstraint::PointLineDistance { line, .. } => {
            // From the foot of the perpendicular to the point.
            let l = ix.lines[line.as_str()];
            let a = ix.point(&l.start);
            let b = ix.point(&l.end);
            let p = anchors[0];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let length = dx.hypot(dy);
            if length <= f64::EPSILON {
                return Err(failure(
                    "sketch",
                    "point-line distance has a zero length line",
                ));
            }
            let ux = dx / length;
            let uy = dy / length;
            let t = (p[0] - a[0]) * ux + (p[1] - a[1]) * uy;
            anchors = vec![[a[0] + t * ux, a[1] + t * uy, 0.0], p];
        }
        _ => {}
    }
    if let Some(contact) = tangent_contact_anchors(ix, contacts, index, constraint) {
        anchors = contact;
    }
    if matches!(constraint, SketchConstraint::Diameter { .. }) && anchors.len() == 2 {
        // Across the full diameter: from the rim's opposite point to the rim.
        let c = anchors[0];
        let r = anchors[1];
        anchors = vec![[2.0 * c[0] - r[0], 2.0 * c[1] - r[1], 0.0], r];
    }
    Ok(anchors)
}

/// The solved contact points of a tangency, when the constraint has them.
fn tangent_contact_anchors(
    ix: &SceneIndex,
    contacts: &Contacts,
    index: usize,
    constraint: &SketchConstraint,
) -> Option<Vec<Point>> {
    let scene =
        |points: &[SketchPoint2]| -> Vec<Point> { points.iter().map(|p| [p.x, p.y, 0.]).collect() };
    Some(match constraint {
        SketchConstraint::SplineSplineTangent { .. } => scene(&contacts.spline_pair[&index].0),
        SketchConstraint::EllipseEllipseTangent { .. } => scene(&contacts.ellipse_pair[&index].0),
        SketchConstraint::SplineEllipseTangent { .. } => scene(&contacts.spline_ellipse[&index].0),
        SketchConstraint::SplineCircleTangent { .. } => {
            scene(&contacts.spline_circle[&index].points)
        }
        SketchConstraint::EllipseCircleTangent { .. } => {
            scene(&contacts.ellipse_circle[&index].points)
        }
        SketchConstraint::LineSplineTangent { .. } => scene(&contacts.line_spline[&index].0),
        SketchConstraint::LineEllipseTangent { .. } => scene(&contacts.line_ellipse[&index]),
        SketchConstraint::LineCircleTangent { line, circle, side } => {
            // Foot of the perpendicular from the center, and the contact.
            let l = ix.lines[line.as_str()];
            let a = ix.point(&l.start);
            let b = ix.point(&l.end);
            let (c, r) = ix.circular_refs[circle.as_str()];
            let c = ix.point(c);
            let r = ix.point(r);
            let radius = (r[0] - c[0]).hypot(r[1] - c[1]);
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let ux = (b[0] - a[0]) / length;
            let uy = (b[1] - a[1]) / length;
            let t = (c[0] - a[0]) * ux + (c[1] - a[1]) * uy;
            let sign = match side {
                SketchLineSide::Left => 1.,
                SketchLineSide::Right => -1.,
            };
            vec![
                [a[0] + t * ux, a[1] + t * uy, 0.0],
                [c[0] + sign * radius * uy, c[1] - sign * radius * ux, 0.0],
            ]
        }
        SketchConstraint::CircleCircleTangent {
            first,
            second,
            mode,
        } => {
            // Each circle's rim point on the line between the centers.
            let (a, ar) = ix.circular_refs[first.as_str()];
            let (b, br) = ix.circular_refs[second.as_str()];
            let a = ix.point(a);
            let ar = ix.point(ar);
            let b = ix.point(b);
            let br = ix.point(br);
            let ra = (ar[0] - a[0]).hypot(ar[1] - a[1]);
            let rb = (br[0] - b[0]).hypot(br[1] - b[1]);
            let distance = (b[0] - a[0]).hypot(b[1] - a[1]);
            let ux = (b[0] - a[0]) / distance;
            let uy = (b[1] - a[1]) / distance;
            let sign = match mode {
                SketchCircleTangency::External => -1.,
                SketchCircleTangency::Internal => 1.,
            };
            vec![
                [a[0] + ra * ux, a[1] + ra * uy, 0.0],
                [b[0] + sign * rb * ux, b[1] + sign * rb * uy, 0.0],
            ]
        }
        _ => return None,
    })
}

/// A 17-point arc between the two lines of an angle dimension, at a quarter
/// of the shorter line's length; empty for every other constraint.
fn angular_arc(ix: &SceneIndex, constraint: &SketchConstraint) -> Vec<Point> {
    let SketchConstraint::Angle { first, second, .. } = constraint else {
        return Vec::new();
    };
    let a = ix
        .sketch
        .lines
        .iter()
        .find(|l| l.id == *first)
        .expect("validated angle line");
    let b = ix
        .sketch
        .lines
        .iter()
        .find(|l| l.id == *second)
        .expect("validated angle line");
    let o = ix.point(&a.start);
    let u = ix.point(&a.end);
    let p = ix.point(&b.start);
    let q = ix.point(&b.end);
    let theta = (u[1] - o[1]).atan2(u[0] - o[0]);
    let end = (q[1] - p[1]).atan2(q[0] - p[0]);
    let delta = end - theta;
    let sweep = delta.sin().atan2(delta.cos());
    let radius = 0.25
        * (u[0] - o[0])
            .hypot(u[1] - o[1])
            .min((q[0] - p[0]).hypot(q[1] - p[1]));
    (0..=16)
        .map(|i| {
            let t = theta + sweep * i as f64 / 16.0;
            [o[0] + radius * t.cos(), o[1] + radius * t.sin(), 0.0]
        })
        .collect()
}

fn label(
    ix: &SceneIndex,
    constraint: &SketchConstraint,
    symbol: &str,
    value: Option<&ScalarExpr>,
) -> Result<String, Failure> {
    let Some(expression) = value else {
        return Ok(symbol.to_owned());
    };
    let target = expression.evaluate(ix.parameters).stage("sketch")?.value;
    Ok(match constraint {
        SketchConstraint::Angle { .. } => format!("∠ {} rad", length_label(target)),
        SketchConstraint::LineAngle { .. } | SketchConstraint::ArcAngle { .. } => {
            format!("{symbol} {} rad", length_label(target))
        }
        _ if symbol == "distance" => format!("{} mm", length_label(target)),
        _ => format!("{symbol} {} mm", length_label(target)),
    })
}

/// Parameters whose controls the viewer links to the constraint: those of
/// its driving value, or for a geometric constraint, those that move the
/// points it relates. Sorted and unique.
fn linked_parameters(
    ix: &SceneIndex,
    constraint: &SketchConstraint,
    value: Option<&ScalarExpr>,
) -> Vec<String> {
    let basis = |s: &SketchSpline| names(&json!(s.basis));
    let ellipse_points =
        |e: &'_ SketchEllipse| [e.center.clone(), e.major.clone(), e.minor.clone()];
    let mut linked: BTreeSet<String> = match constraint {
        SketchConstraint::EqualRadius { first, second } => {
            ix.point_parameters([first, second].into_iter().flat_map(|curve| {
                let (center, rim) = ix.circular_refs[curve.as_str()];
                [center, rim]
            }))
        }
        SketchConstraint::CrossingPoint {
            point,
            first,
            second,
            near,
            maximum_distance,
        } => {
            let mut linked: BTreeSet<String> = names(&json!([near, maximum_distance]))
                .into_iter()
                .collect();
            linked.extend(ix.point_parameters([point.as_str()]));
            for id in [first, second] {
                let (points, weights) = curve_points_and_weights(ix, id);
                linked.extend(weights);
                linked.extend(ix.driving_parameters(points));
            }
            linked
        }
        SketchConstraint::SplinePoint {
            point,
            spline,
            fraction,
        } => {
            let source = ix.splines[spline.as_str()];
            let mut linked = ix.point_parameters(
                std::iter::once(point.as_str()).chain(source.points.iter().map(String::as_str)),
            );
            linked.extend(fraction.parameter_names().into_iter().map(str::to_owned));
            if let Some(b) = &source.basis {
                for weight in &b.weights {
                    linked.extend(weight.parameter_names().into_iter().map(str::to_owned));
                }
            }
            linked
        }
        SketchConstraint::WeightedPoint { point, terms } => {
            let mut linked = ix.point_parameters(
                std::iter::once(point.as_str()).chain(terms.iter().map(|t| t.point.as_str())),
            );
            for term in terms {
                linked.extend(term.weight.parameter_names().into_iter().map(str::to_owned));
            }
            linked
        }
        SketchConstraint::Concentric { first, second } => ix.point_parameters(
            [first, second]
                .into_iter()
                .map(|id| ix.centers[id.as_str()]),
        ),
        SketchConstraint::Midpoint { point, line } => {
            let l = ix.lines[line.as_str()];
            ix.point_parameters([point.as_str(), l.start.as_str(), l.end.as_str()])
        }
        SketchConstraint::SplineSplineTangent {
            first,
            second,
            point,
        } => {
            let (a, b) = (ix.splines[first.as_str()], ix.splines[second.as_str()]);
            let mut linked = ix.driving_parameters(
                std::iter::once(point.as_str())
                    .chain(a.points.iter().map(String::as_str))
                    .chain(b.points.iter().map(String::as_str)),
            );
            linked.extend(basis(a));
            linked.extend(basis(b));
            linked
        }
        SketchConstraint::EllipseEllipseTangent {
            first,
            second,
            point,
        } => {
            let ids = [point.clone()]
                .into_iter()
                .chain(ellipse_points(ix.ellipses[first.as_str()]))
                .chain(ellipse_points(ix.ellipses[second.as_str()]))
                .collect::<Vec<_>>();
            ix.driving_parameters(ids.iter().map(String::as_str))
        }
        SketchConstraint::SplineEllipseTangent {
            spline,
            ellipse,
            point,
        } => {
            let s = ix.splines[spline.as_str()];
            let ids = [point.clone()]
                .into_iter()
                .chain(ellipse_points(ix.ellipses[ellipse.as_str()]))
                .chain(s.points.iter().cloned())
                .collect::<Vec<_>>();
            let mut linked = ix.driving_parameters(ids.iter().map(String::as_str));
            linked.extend(basis(s));
            linked
        }
        SketchConstraint::SplineCircleTangent {
            spline,
            circle,
            point,
        } => {
            let s = ix.splines[spline.as_str()];
            let mut ids = circle_points(ix, circle);
            ids.push(point.as_str());
            ids.extend(s.points.iter().map(String::as_str));
            let mut linked = ix.driving_parameters(ids);
            linked.extend(basis(s));
            linked
        }
        SketchConstraint::EllipseCircleTangent {
            ellipse,
            circle,
            point,
        } => {
            let e = ix.ellipses[ellipse.as_str()];
            let mut ids = circle_points(ix, circle);
            ids.push(point.as_str());
            ids.extend([e.center.as_str(), e.major.as_str(), e.minor.as_str()]);
            ix.driving_parameters(ids)
        }
        SketchConstraint::LineSplineTangent {
            line,
            spline,
            point,
        } => {
            let l = ix.lines[line.as_str()];
            let s = ix.splines[spline.as_str()];
            let mut linked = ix.point_parameters(
                [l.start.as_str(), l.end.as_str(), point.as_str()]
                    .into_iter()
                    .chain(s.points.iter().map(String::as_str)),
            );
            linked.extend(basis(s));
            linked
        }
        SketchConstraint::LineEllipseTangent { line, ellipse, .. } => {
            let l = ix.lines[line.as_str()];
            let e = ix.ellipses[ellipse.as_str()];
            ix.driving_parameters([
                l.start.as_str(),
                l.end.as_str(),
                e.center.as_str(),
                e.major.as_str(),
                e.minor.as_str(),
            ])
        }
        SketchConstraint::LineCircleTangent { line, circle, .. } => {
            let l = ix.lines[line.as_str()];
            let (c, r) = ix.circular_refs[circle.as_str()];
            ix.point_parameters([l.start.as_str(), l.end.as_str(), c, r])
        }
        SketchConstraint::CircleCircleTangent { first, second, .. } => {
            let (a, b) = ix.circular_refs[first.as_str()];
            let (c, d) = ix.circular_refs[second.as_str()];
            ix.point_parameters([a, b, c, d])
        }
        _ => value
            .map(|v| v.parameter_names().into_iter().map(str::to_owned).collect())
            .unwrap_or_default(),
    };
    // A tangent arc's end moves with its span, so its controls link too.
    let arcs: &[&String] = match constraint {
        SketchConstraint::LineCircleTangent { circle, .. }
        | SketchConstraint::SplineCircleTangent { circle, .. } => &[circle],
        SketchConstraint::CircleCircleTangent { first, second, .. } => &[first, second],
        _ => &[],
    };
    for id in arcs {
        if let Some(end) = ix.arc_ends.get(id.as_str()) {
            linked.extend(ix.point_controls[end].iter().cloned());
        }
    }
    linked.into_iter().collect()
}

/// A circle's center and rim, plus its end point when it is an arc.
fn circle_points<'a>(ix: &SceneIndex<'a>, circle: &str) -> Vec<&'a str> {
    let (c, r) = ix.circular_refs[circle];
    let mut ids = vec![c, r];
    if let Some(end) = ix.arc_ends.get(circle) {
        ids.push(end);
    }
    ids
}

/// The points that shape a curve, and for a weighted spline the parameters
/// of its weights.
fn curve_points_and_weights<'a>(ix: &SceneIndex<'a>, id: &str) -> (Vec<&'a str>, Vec<String>) {
    use occt_parametric_core::sketch::Entity;
    match ix.entities[id] {
        Entity::Line(l) => (vec![&l.start, &l.end], vec![]),
        Entity::Circle(c) => (vec![&c.center, &c.rim], vec![]),
        Entity::Arc(a) => (vec![&a.center, &a.start, &a.end], vec![]),
        Entity::Ellipse(e) => (
            std::iter::once(e.center.as_str())
                .chain([e.major.as_str(), e.minor.as_str()])
                .chain(e.arc_ends().into_iter().flat_map(|(a, b)| [a, b]))
                .collect(),
            vec![],
        ),
        Entity::Spline(s) => (
            s.points.iter().map(String::as_str).collect(),
            s.basis
                .iter()
                .flat_map(|b| &b.weights)
                .flat_map(|w| w.parameter_names().into_iter().map(str::to_owned))
                .collect(),
        ),
    }
}

/// The unit of the constraint's `max_residual`.
fn residual_unit(constraint: &SketchConstraint) -> &'static str {
    match constraint {
        SketchConstraint::Angle { .. }
        | SketchConstraint::LineAngle { .. }
        | SketchConstraint::ArcAngle { .. } => "rad",
        SketchConstraint::LineSplineTangent { .. }
        | SketchConstraint::SplineCircleTangent { .. }
        | SketchConstraint::SplineSplineTangent { .. }
        | SketchConstraint::EllipseEllipseTangent { .. }
        | SketchConstraint::SplineEllipseTangent { .. }
        | SketchConstraint::EllipseCircleTangent { .. }
        | SketchConstraint::CurvatureContinuous { .. } => "mixed",
        SketchConstraint::Parallel { .. }
        | SketchConstraint::Perpendicular { .. }
        | SketchConstraint::Tangent { .. } => "dimensionless",
        _ => "mm",
    }
}

/// A selected crossing's search window and how far the solved point sits
/// from its center.
fn crossing_window(
    ix: &SceneIndex,
    constraint: &SketchConstraint,
) -> Result<Option<Value>, Failure> {
    let SketchConstraint::CrossingPoint {
        point,
        near,
        maximum_distance,
        ..
    } = constraint
    else {
        return Ok(None);
    };
    let near = near.evaluate(ix.parameters).stage("sketch")?;
    let radius = maximum_distance
        .evaluate(ix.parameters)
        .stage("sketch")?
        .value;
    let center = [near.x.value, near.y.value, 0.];
    let target = ix.point(point);
    let distance = (target[0] - center[0]).hypot(target[1] - center[1]);
    Ok(Some(
        json!({"center": center, "radius": radius, "distance": distance}),
    ))
}

/// Position and tangent residuals of a solved curve-to-curve contact.
fn contact_residuals(contacts: &Contacts, index: usize) -> Option<Value> {
    let pair = contacts
        .spline_pair
        .get(&index)
        .or_else(|| contacts.ellipse_pair.get(&index))
        .or_else(|| contacts.spline_ellipse.get(&index));
    if let Some((p, sine)) = pair {
        return Some(json!({
            "position_residual_mm": (p[0].x - p[1].x).abs()
                .max((p[0].y - p[1].y).abs())
                .max((p[0].x - p[2].x).abs())
                .max((p[0].y - p[2].y).abs()),
            "tangent_sine": sine,
            "residual_units": ["mm", "mm", "mm", "mm", "dimensionless"],
        }));
    }
    let circle = contacts
        .spline_circle
        .get(&index)
        .or_else(|| contacts.ellipse_circle.get(&index));
    if let Some(c) = circle {
        return Some(json!({
            "position_residual_mm": (c.points[0].x - c.points[1].x).abs()
                .max((c.points[0].y - c.points[1].y).abs())
                .max((c.points[0].x - c.points[2].x).hypot(c.points[0].y - c.points[2].y)),
            "tangent_sine": c.tangent_sine,
            "arc_span_residual_mm": c.arc_span_residual_mm,
            "residual_units": if c.arc_span_residual_mm.is_some() {
                vec!["mm", "mm", "mm", "dimensionless", "mm"]
            } else {
                vec!["mm", "mm", "mm", "dimensionless"]
            },
        }));
    }
    contacts.line_spline.get(&index).map(|(points, sine)| {
        json!({
            "position_residual_mm": (points[0].x - points[1].x).abs()
                .max((points[0].y - points[1].y).abs())
                .max((points[0].x - points[2].x).hypot(points[0].y - points[2].y)),
            "tangent_sine": sine,
            "residual_units": ["mm", "mm", "mm", "dimensionless"],
        })
    })
}
