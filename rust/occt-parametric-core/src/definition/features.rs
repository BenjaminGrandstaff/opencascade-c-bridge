//! Feature operations and their hole, thread, rib, fillet, extrude, revolve, sweep, and loft options.

use super::*;

/// A full-diameter blind bore depth or a bore through the complete input along its
/// axis line. Through-all covers both directions from the supplied position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HoleExtent {
    Blind {
        depth: ScalarExpr,
    },
    ThroughAll,
    /// One selected bounded face, resolved against the hole input.
    UpToFace {
        face: Box<FaceSelector>,
    },
    /// Nearest whole-profile forward cutoff among the hole input's faces.
    UpToNext,
}

/// Shape below a blind hole's full-diameter bore depth.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HoleBottom {
    #[default]
    Flat,
    /// Included point angle in scalar radians (0 < angle < pi).
    /// The conical tip adds diameter / (2*tan(angle/2)) to the bore depth.
    /// The complete tip must remain within the input material.
    DrillPoint { angle_radians: ScalarExpr },
}

/// Entry recess, starting at the hole position along its axis.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HoleFinish {
    #[default]
    Plain,
    Counterbore {
        diameter: ScalarExpr,
        depth: ScalarExpr,
        /// Diameter of an optional 60° countersink at the counterbore's floor,
        /// narrowing into the bore, that clears the fillet under a socket
        /// head (schema 164). No wider than the bore, it cuts nothing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        relief: Option<ScalarExpr>,
    },
    /// Included cone angle in scalar radians, strictly between zero and pi.
    Countersink {
        diameter: ScalarExpr,
        angle_radians: ScalarExpr,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThreadHandedness {
    Right,
    Left,
}

/// Caller-supplied internal-thread intent, not a standards lookup. The hole
/// diameter remains the explicit cylindrical bore (tap drill) diameter.
/// With `modeled`, the hole also cuts the thread geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ThreadSpecification {
    pub designation: String,
    pub nominal_diameter: ScalarExpr,
    pub pitch: ScalarExpr,
    pub handedness: ThreadHandedness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modeled: Option<ModeledThread>,
    /// A Unified (ASME B1.1) internal class (schema 152): the nominal
    /// diameter and pitch must be a size of its series, the designation must
    /// be the standard one (`1/4-20 UNC-2B`, with `-LH` when left-handed),
    /// and the bore must lie within the class's minor-diameter limits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unified: Option<crate::screw_threads::UnifiedThreadSpec>,
}

/// Cuts an ISO 68-1 basic-profile internal thread of the callout's nominal
/// diameter, pitch and handedness into the bore, from the hole entry along
/// its axis. The bore must lie between the basic minor and nominal
/// diameters. Blind holes keep the groove at least half a pitch above the
/// bore bottom; omitted `length` threads the whole usable bore.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModeledThread {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<ScalarExpr>,
    /// Axial length after `length` over which the groove fades out into the
    /// bore (schema 114). Blind holes fit length plus runout above the floor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runout: Option<ScalarExpr>,
}

/// Which side of a sheet a `Thicken` grows toward.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ThickenSide {
    /// Along the sheet's face normals.
    #[default]
    Normal,
    /// Against the face normals.
    Reverse,
    /// Half the thickness to each side of the sheet.
    Symmetric,
}

/// How curve pattern copies follow their path.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CurvePatternOrientation {
    /// Copies keep the input's orientation and only move.
    #[default]
    Fixed,
    /// Copies turn with the path's tangent, carried along it without twist.
    Tangent,
}

/// How fill pattern sites are laid out.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum FillPatternLayout {
    /// Rows directly above one another.
    #[default]
    Grid,
    /// Every other row shifted by half a spacing.
    Staggered,
}

/// Which side of a split plane a `Split` keeps.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SplitKeep {
    /// The side the plane normal points to.
    #[default]
    Positive,
    Negative,
    /// Both sides, as one compound of their solids.
    Both,
}

/// How a rib's total thickness is placed relative to its profile plane.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RibThicknessMode {
    /// Extrude from the profile plane along the supplied direction.
    #[default]
    OneSided,
    /// Place half the total thickness on each side of the profile plane.
    Centered,
}

/// The bounded planar region used before applying rib thickness.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RibProfileMode {
    #[default]
    Closed,
    /// Close an open chain with its translated reversed copy and straight end
    /// bridges. The length-valued offset must produce a simple planar boundary.
    OpenStrip { offset: VectorExpr },
    /// Advance a straight open chain perpendicularly to its first body contact.
    /// Direction is dimensionless; maximum_length is a positive bounded reach.
    /// The whole translated chain must meet the first contact.
    OpenToNext {
        direction: VectorExpr,
        maximum_length: ScalarExpr,
    },
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Terminal derivative of a cubic Hermite loft, along increasing station order.
/// Direction is dimensionless and transverse to the terminal profile plane;
/// magnitude is a positive length per station interval.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoftEndConstraint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<VectorExpr>,
    /// Derive the forward normal of the terminal outer profile (schema 170).
    /// Exactly one of normal_to_profile or direction must be supplied.
    #[serde(default, skip_serializing_if = "is_false")]
    pub normal_to_profile: bool,
    pub magnitude: ScalarExpr,
}

/// Explicit boundary correspondence for one saved loft profile (schema 171).
/// Start points are family-space lengths. Multi-edge profiles require a vertex;
/// one full periodic edge also supports an exact continuous seam anchor.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoftProfileAlignment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_point: Option<VectorExpr>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub reverse: bool,
    /// Exact family-space boundary partitions, applied before the start anchor (schema 172).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 128))]
    pub split_points: Vec<VectorExpr>,
}

/// An interior sample of a smooth radius law. Position is dimensionless and
/// strictly between 0 and 1; radius is a positive length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FilletRadiusStation {
    pub position: ScalarExpr,
    pub radius: ScalarExpr,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FilletSpineDirection {
    #[default]
    Kernel,
    Reversed,
    /// Start at the contour endpoint nearest this length-valued point.
    FromPoint {
        point: VectorExpr,
    },
}

/// End condition for a planar profile extrusion. Geometric limits must
/// terminate the entire profile strictly forward, using their finite boundaries.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExtrudeExtent {
    /// The direction vector is the full length and direction of travel.
    #[default]
    Distance,
    /// Total length is split equally about the sketch plane.
    Symmetric,
    /// The vector supplies orientation; its magnitude is ignored.
    UpToFace {
        target: String,
        face: Box<FaceSelector>,
    },
    /// Nearest forward face terminating the complete profile. Crossing
    /// competing limits are ambiguous and require an explicit face selector.
    /// The vector supplies orientation; its magnitude is ignored.
    UpToNext { target: String },
}

/// Angular extent of a profile revolution. Angles are signed radians.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RevolveExtent {
    /// Begin at the source sketch plane and sweep through the signed angle.
    #[default]
    Angle,
    /// Sweep from minus half the angle to plus half about the sketch plane.
    Symmetric,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FeatureOperation {
    SheetMetal(SheetMetalOperation),
    SheetMetalFlat(SheetMetalFlatOperation),
    Box(BoxOperation),
    Sweep(SweepOperation),
    Loft(LoftOperation),
    ProfileLoft(ProfileLoftOperation),
    Cylinder(CylinderOperation),
    StandardPart(StandardPartOperation),
    FastenedJoint(FastenedJointOperation),
    JointHoles(JointHolesOperation),
    Cone(ConeOperation),
    Sphere(SphereOperation),
    SketchFace(SketchFaceOperation),
    SketchWire(SketchWireOperation),
    SketchOpenWire(SketchOpenWireOperation),
    PlanarRegion(PlanarRegionOperation),
    Extrude(ExtrudeOperation),
    Rib(RibOperation),
    Revolve(RevolveOperation),
    Translate(TranslateOperation),
    Mirror(MirrorOperation),
    Scale(ScaleOperation),
    Rotate(RotateOperation),
    Thread(ThreadOperation),
    Helix(HelixOperation),
    Fuse(FuseOperation),
    Cut(CutOperation),
    Hole(HoleOperation),
    Common(CommonOperation),
    CircularPattern(CircularPatternOperation),
    LinearPattern(LinearPatternOperation),
    CurvePattern(CurvePatternOperation),
    FillPattern(FillPatternOperation),
    TablePattern(TablePatternOperation),
    Compound(CompoundOperation),
    Sew(SewOperation),
    MakeSolid(MakeSolidOperation),
    Fillet(FilletOperation),
    VariableFillet(VariableFilletOperation),
    Chamfer(ChamferOperation),
    Unify(UnifyOperation),
    Split(SplitOperation),
    Thicken(ThickenOperation),
    Offset(OffsetOperation),
    Hollow(HollowOperation),
    Draft(DraftOperation),
    RemoveFaces(RemoveFacesOperation),
    OffsetFaces(OffsetFacesOperation),
    MoveFaces(MoveFacesOperation),
    StepSolid(StepSolidOperation),
    ReplacePlanarFace(ReplacePlanarFaceOperation),
}

impl FeatureOperation {
    /// Names of family references used by this operation, for authoring tools.
    pub fn named_reference_names(&self) -> Vec<&str> {
        self.reference_names()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    /// Named references used by this operation's selectors.
    pub fn reference_names(&self) -> Vec<(&str, ReferenceUse)> {
        let mut names = Vec::new();
        crate::with_feature_operation!(self, op => op.reference_names(&mut names));
        names
    }

    /// Inputs whose topology contributes to this output. Selector targets,
    /// face support and projection sources are build dependencies only.
    pub fn topology_inputs(&self) -> Vec<&str> {
        crate::with_feature_operation!(self, op => op.topology_inputs())
    }

    /// Direct output dependencies, including embedded selectors.
    /// Use `FamilyDefinition::feature_inputs` to expand named references.
    pub fn dependencies(&self) -> Vec<&str> {
        crate::with_feature_operation!(self, op => op.dependencies())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FeatureDefinition {
    pub id: String,
    pub operation: FeatureOperation,
}

/// How a sweep's twist or scale goes from its start to its end value along
/// the path's length.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SweepLaw {
    /// In proportion to the length swept.
    #[default]
    Linear,
    /// 3t² − 2t³ of the fraction swept: level at both ends.
    Smooth,
}

/// A sweep's turn about its path (schema 175): `angle_radians` (finite,
/// dimensionless) from the start to the end, relative to least-twist
/// transport. Needs the corrected-Frenet orientation and a path without
/// sharp corners.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepTwist {
    pub angle_radians: ScalarExpr,
    #[serde(default)]
    pub law: SweepLaw,
}

/// A sweep's size along its path (schema 175): from 1 at the start to the
/// positive dimensionless `end` factor at the end, about the path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepScale {
    pub end: ScalarExpr,
    #[serde(default)]
    pub law: SweepLaw,
}

/// A guide rail (schema 175): the edge or wire output `input`, beside the
/// path and crossing every plane normal to it, which the profile turns to
/// keep facing. With `scales`, the profile is also resized about the path
/// in proportion to the rail's distance, so a profile touching the rail at
/// the start keeps touching it. Needs the corrected-Frenet orientation, and
/// excludes a twist (and, when scaling, a scale law).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepGuide {
    pub input: String,
    #[serde(default)]
    pub scales: bool,
}

/// A further profile of a sweep (schema 175): output `profile`, placed
/// across the path at `position`, a dimensionless fraction of the path's
/// length (increasing along the list, the last at 1). The sweep blends
/// smoothly from the profile through each section; a sketch on a
/// `path_plane` datum at the same position keeps a section in place.
/// Sections exclude a scale and a scaling guide, and holed profiles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepSection {
    pub profile: String,
    pub position: ScalarExpr,
}

/// How a swept profile turns as it follows its path.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SweepOrientation {
    /// Least twist; the usual choice.
    #[default]
    CorrectedFrenet,
    /// Follows the path's curvature frame.
    Frenet,
    /// Keeps the profile's normal-side axis along a dimensionless direction.
    Binormal { direction: VectorExpr },
    /// Never rotates: every section stays parallel to the first.
    Fixed,
}

/// A closed planar outline for a loft, in dimensionless profile units (for an
/// airfoil, fractions of chord). Each profile point (u, v) is rotated by
/// `rotation_radians` about `pivot`, counterclockwise from `x_axis` toward
/// `y_axis`, scaled by the length `scale`, and placed at
/// `origin + scale * (u * x_axis + v * y_axis)`. The axes are dimensionless,
/// nonzero, and perpendicular. The first point is not repeated at the end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LoftSection {
    pub profile: Vec<[f64; 2]>,
    pub origin: VectorExpr,
    pub x_axis: VectorExpr,
    pub y_axis: VectorExpr,
    pub scale: ScalarExpr,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_radians: Option<ScalarExpr>,
    #[serde(default, skip_serializing_if = "is_origin")]
    pub pivot: [f64; 2],
}

fn is_origin(point: &[f64; 2]) -> bool {
    *point == [0.0, 0.0]
}
