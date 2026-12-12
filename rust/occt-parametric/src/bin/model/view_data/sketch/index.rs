//! Lookups over one solved sketch, built once and shared by every stage.

use super::*;
use occt_parametric_core::sketch::{Entity, SketchEllipseCircleContact};

/// A point in sketch-local scene coordinates (z is always 0).
pub(super) type Point = [f64; 3];

/// The solved sketch and the indexes the annotation stages look things up
/// in: O(points + curves) to build, so no stage scans every entity.
pub(super) struct SceneIndex<'a> {
    pub(super) sketch: &'a SketchDefinition,
    pub(super) parameters: &'a HashMap<String, ParameterValue>,
    pub(super) solution: &'a SketchSolution,
    /// Solved points by ID.
    pub(super) point_map: BTreeMap<String, Point>,
    /// Circle or arc ID → (center, rim or arc start).
    pub(super) circular_refs: HashMap<&'a str, (&'a str, &'a str)>,
    /// Arc ID → end point.
    pub(super) arc_ends: HashMap<&'a str, &'a str>,
    /// Circle, arc or ellipse ID → center point.
    pub(super) centers: HashMap<&'a str, &'a str>,
    pub(super) splines: HashMap<&'a str, &'a SketchSpline>,
    pub(super) lines: HashMap<&'a str, &'a SketchLine>,
    pub(super) ellipses: HashMap<&'a str, &'a SketchEllipse>,
    pub(super) entities: HashMap<&'a str, Entity<'a>>,
    /// Point ID → parameters in its coordinate expressions.
    pub(super) point_controls: HashMap<&'a str, Vec<String>>,
    /// Point ID → parameters of the distance, angle and radius dimensions
    /// that drive it. Free ellipse axes, for example, are placed this way
    /// rather than by coordinate expressions.
    pub(super) dimension_point_controls: HashMap<&'a str, BTreeSet<String>>,
}

impl<'a> SceneIndex<'a> {
    pub(super) fn new(
        sketch: &'a SketchDefinition,
        parameters: &'a HashMap<String, ParameterValue>,
        solution: &'a SketchSolution,
    ) -> Self {
        let point_map = solution
            .points
            .iter()
            .map(|(id, p)| (id.clone(), [p.x, p.y, 0.0]))
            .collect();
        let circular_refs: HashMap<_, _> = sketch
            .circles
            .iter()
            .map(|c| (c.id.as_str(), (c.center.as_str(), c.rim.as_str())))
            .chain(
                sketch
                    .arcs
                    .iter()
                    .map(|a| (a.id.as_str(), (a.center.as_str(), a.start.as_str()))),
            )
            .collect();
        let arc_ends = sketch
            .arcs
            .iter()
            .map(|a| (a.id.as_str(), a.end.as_str()))
            .collect();
        let centers = sketch
            .circles
            .iter()
            .map(|c| (c.id.as_str(), c.center.as_str()))
            .chain(
                sketch
                    .arcs
                    .iter()
                    .map(|a| (a.id.as_str(), a.center.as_str())),
            )
            .chain(
                sketch
                    .ellipses
                    .iter()
                    .map(|e| (e.id.as_str(), e.center.as_str())),
            )
            .collect();
        let lines: HashMap<_, _> = sketch.lines.iter().map(|l| (l.id.as_str(), l)).collect();
        let point_controls = sketch
            .points
            .iter()
            .map(|p| (p.id.as_str(), names(&json!([p.x, p.y]))))
            .collect();
        let dimension_point_controls =
            dimension_point_controls(&sketch.constraints, &circular_refs, &lines);
        Self {
            sketch,
            parameters,
            solution,
            point_map,
            circular_refs,
            arc_ends,
            centers,
            splines: sketch.splines.iter().map(|s| (s.id.as_str(), s)).collect(),
            lines,
            ellipses: sketch.ellipses.iter().map(|e| (e.id.as_str(), e)).collect(),
            entities: sketch.entities(),
            point_controls,
            dimension_point_controls,
        }
    }

    /// The solved position of a point; panics on an unknown ID, which
    /// validation rules out.
    pub(super) fn point(&self, id: &str) -> Point {
        self.point_map[id]
    }

    /// The solved midpoint of a line.
    pub(super) fn line_midpoint(&self, line: &SketchLine) -> Point {
        let (a, b) = (self.point(&line.start), self.point(&line.end));
        [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, 0.0]
    }

    /// Label anchor for a curve dimension: the center of a circle, arc or
    /// ellipse, or a spline's first point. Lines have none; callers use
    /// their midpoint.
    pub(super) fn curve_anchor(&self, id: &str) -> Option<String> {
        self.centers
            .get(id)
            .map(|c| (*c).to_owned())
            .or_else(|| self.splines.get(id).map(|s| s.points[0].clone()))
    }

    /// Parameters in the coordinate expressions of `ids`.
    pub(super) fn point_parameters<'i>(
        &self,
        ids: impl IntoIterator<Item = &'i str>,
    ) -> BTreeSet<String> {
        ids.into_iter()
            .flat_map(|id| self.point_controls[id].iter().cloned())
            .collect()
    }

    /// Parameters that move `ids`: their coordinate expressions and the
    /// dimensions that drive them.
    pub(super) fn driving_parameters<'i>(
        &self,
        ids: impl IntoIterator<Item = &'i str>,
    ) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for id in ids {
            names.extend(self.point_controls[id].iter().cloned());
            if let Some(dimensions) = self.dimension_point_controls.get(id) {
                names.extend(dimensions.iter().cloned());
            }
        }
        names
    }
}

fn dimension_point_controls<'a>(
    constraints: &'a [SketchConstraint],
    circular_refs: &HashMap<&'a str, (&'a str, &'a str)>,
    lines: &HashMap<&'a str, &'a SketchLine>,
) -> HashMap<&'a str, BTreeSet<String>> {
    let mut controls: HashMap<&str, BTreeSet<String>> = HashMap::new();
    for constraint in constraints {
        let (ids, value) = match constraint {
            SketchConstraint::Radius { curve, value }
            | SketchConstraint::Diameter { curve, value } => {
                let (c, r) = circular_refs[curve.as_str()];
                (vec![c, r], value)
            }
            SketchConstraint::PointLineDistance { point, line, value } => {
                let l = lines[line.as_str()];
                (
                    vec![point.as_str(), l.start.as_str(), l.end.as_str()],
                    value,
                )
            }
            SketchConstraint::Distance {
                first,
                second,
                value,
            }
            | SketchConstraint::HorizontalDistance {
                first,
                second,
                value,
            }
            | SketchConstraint::VerticalDistance {
                first,
                second,
                value,
            } => (vec![first.as_str(), second.as_str()], value),
            SketchConstraint::Angle {
                first,
                second,
                value,
            } => {
                let a = lines[first.as_str()];
                let b = lines[second.as_str()];
                (
                    vec![
                        a.start.as_str(),
                        a.end.as_str(),
                        b.start.as_str(),
                        b.end.as_str(),
                    ],
                    value,
                )
            }
            _ => continue,
        };
        for id in ids {
            controls
                .entry(id)
                .or_default()
                .extend(value.parameter_names().into_iter().map(str::to_owned));
        }
    }
    controls
}

/// Solved tangent contacts, keyed by constraint index: where each curve pair
/// touches and how well the tangents agree.
pub(super) struct Contacts {
    pub(super) spline_pair: HashMap<usize, ([SketchPoint2; 3], f64)>,
    pub(super) ellipse_pair: HashMap<usize, ([SketchPoint2; 3], f64)>,
    pub(super) spline_ellipse: HashMap<usize, ([SketchPoint2; 3], f64)>,
    pub(super) spline_circle: HashMap<usize, SketchSplineCircleContact>,
    pub(super) ellipse_circle: HashMap<usize, SketchEllipseCircleContact>,
    pub(super) line_spline: HashMap<usize, ([SketchPoint2; 3], f64)>,
    pub(super) line_ellipse: HashMap<usize, [SketchPoint2; 2]>,
}

impl Contacts {
    pub(super) fn new(
        sketch: &SketchDefinition,
        parameters: &HashMap<String, ParameterValue>,
        solution: &SketchSolution,
    ) -> Result<Self, Failure> {
        // Same order as before the split, so the first failure reported is
        // unchanged.
        let ellipse_pair = sketch
            .ellipse_ellipse_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let spline_pair = sketch
            .spline_spline_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let spline_ellipse = sketch
            .spline_ellipse_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let ellipse_circle = sketch
            .ellipse_circle_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let spline_circle = sketch
            .spline_circle_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let line_spline = sketch
            .line_spline_tangent_contacts(parameters, solution)
            .stage("sketch")?;
        let line_ellipse = sketch
            .line_ellipse_tangent_contacts(solution)
            .stage("sketch")?;
        Ok(Self {
            spline_pair,
            ellipse_pair,
            spline_ellipse,
            spline_circle,
            ellipse_circle,
            line_spline,
            line_ellipse,
        })
    }
}
