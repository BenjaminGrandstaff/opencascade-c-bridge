#ifndef OCCT_BRIDGE_H
#define OCCT_BRIDGE_H

#include <stddef.h>
#include <stdint.h>

#define OCCT_BRIDGE_ABI_VERSION 87u
#define OCCT_BRIDGE_INVALID_SHAPE_ID UINT64_C(0)

#if defined(_WIN32) && defined(OCCT_BRIDGE_BUILD_SHARED)
#define OCCT_BRIDGE_API __declspec(dllexport)
#elif defined(_WIN32)
#define OCCT_BRIDGE_API __declspec(dllimport)
#elif defined(__GNUC__) || defined(__clang__)
#define OCCT_BRIDGE_API __attribute__((visibility("default")))
#else
#define OCCT_BRIDGE_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

typedef struct occt_bridge_session occt_bridge_session_t;
typedef uint64_t occt_bridge_shape_id_t;

typedef int32_t occt_bridge_shape_type_t;
enum {
    OCCT_BRIDGE_SHAPE_COMPOUND = 1,
    OCCT_BRIDGE_SHAPE_COMPSOLID = 2,
    OCCT_BRIDGE_SHAPE_SOLID = 3,
    OCCT_BRIDGE_SHAPE_SHELL = 4,
    OCCT_BRIDGE_SHAPE_FACE = 5,
    OCCT_BRIDGE_SHAPE_WIRE = 6,
    OCCT_BRIDGE_SHAPE_EDGE = 7,
    OCCT_BRIDGE_SHAPE_VERTEX = 8
};

typedef int32_t occt_bridge_history_relation_t;
enum {
    OCCT_BRIDGE_HISTORY_GENERATED = 1,
    OCCT_BRIDGE_HISTORY_MODIFIED = 2
};

/* ABI 72: bounded, geometry-preserving B-spline basis transformation.
 * Coefficients are row-major [output pole][input pole] in homogeneous space.
 * Caller supplies >=514 knot slots and >=256*input_pole_count coefficients.
 * No shapes are created; input poles are limited to 256. action: 0 insert one
 * internal knot occurrence, 1 elevate to target_degree. Outputs valid on OK. */
typedef struct occt_bridge_bspline_basis {
    int32_t degree;
    int32_t periodic;
    size_t pole_count;
    size_t knot_count;
    const double* knots;
    const int32_t* multiplicities;
} occt_bridge_bspline_basis_t;
typedef struct occt_bridge_bspline_refinement {
    int32_t degree;
    size_t pole_count;
    size_t knot_count;
    double* knots;
    int32_t* multiplicities;
    double* coefficients;
    size_t knot_capacity;
    size_t coefficient_capacity;
} occt_bridge_bspline_refinement_t;

typedef struct occt_bridge_vec3 {
    double x;
    double y;
    double z;
} occt_bridge_vec3_t;

typedef struct occt_bridge_bounds {
    occt_bridge_vec3_t min;
    occt_bridge_vec3_t max;
} occt_bridge_bounds_t;

typedef int32_t occt_bridge_light_type_t;
enum {
    OCCT_BRIDGE_LIGHT_AMBIENT = 0,
    OCCT_BRIDGE_LIGHT_DIRECTIONAL = 1,
    OCCT_BRIDGE_LIGHT_POSITIONAL = 2,
    OCCT_BRIDGE_LIGHT_SPOTLIGHT = 3
};

typedef struct occt_bridge_light_desc {
    occt_bridge_light_type_t type;
    occt_bridge_vec3_t position;
    occt_bridge_vec3_t direction;
    occt_bridge_vec3_t color;
    double intensity;
    double range;
    double spot_angle_degrees;
    int cast_shadows;
} occt_bridge_light_desc_t;

typedef struct occt_bridge_wall_torch_result {
    occt_bridge_shape_id_t fixture_shape;
    occt_bridge_shape_id_t flame_shape;
    occt_bridge_light_desc_t light;
} occt_bridge_wall_torch_result_t;

typedef int32_t occt_bridge_status_t;
enum {
    OCCT_BRIDGE_OK = 0,
    OCCT_BRIDGE_INVALID_ARGUMENT = 1,
    OCCT_BRIDGE_UNSUPPORTED_ABI = 2,
    OCCT_BRIDGE_SHAPE_NOT_FOUND = 3,
    OCCT_BRIDGE_INVALID_GEOMETRY = 4,
    OCCT_BRIDGE_IO_ERROR = 5,
    OCCT_BRIDGE_KERNEL_ERROR = 6,
    OCCT_BRIDGE_ALLOCATION_FAILED = 7,
    OCCT_BRIDGE_INTERNAL_ERROR = 8
};

/*
 * Per-session behavior for kernel results. Defaults: validate_results = 1,
 * heal_invalid_results = 0, boolean_fuzzy_tolerance = 0.0.
 *
 * validate_results: check results of booleans, fillets, chamfers, offsets,
 *   hollowing, draft, sewing, and STEP and BREP import with BRepCheck; an invalid
 *   result returns OCCT_BRIDGE_INVALID_GEOMETRY instead of being stored.
 * heal_invalid_results: repair an invalid result with shape fixing and store
 *   it when the repair is valid, recording a warning; requires validation.
 *   Operation history is carried through the repair.
 * boolean_fuzzy_tolerance: treat boolean input faces and edges closer than
 *   this distance as coincident; 0 performs exact booleans.
 */
/*
 * Structured failure diagnostics. A fillet, chamfer, offset, hollow, draft, or
 * boolean that fails in the kernel, and any operation or import whose result
 * fails validation, records what OCCT reported about the cause. Diagnostics
 * describe the most recent call and are cleared when the next call starts;
 * the diagnostic queries and occt_bridge_shape_release leave them intact.
 * At most OCCT_BRIDGE_MAX_DIAGNOSTICS are kept per call, and the last error
 * notes how many were omitted.
 */
#define OCCT_BRIDGE_MAX_DIAGNOSTICS 64u

typedef int32_t occt_bridge_diagnostic_kind_t;
enum {
    /* A selected edge whose fillet contour failed; code is a ChFiDS_ErrorStatus. */
    OCCT_BRIDGE_DIAGNOSTIC_FILLET_EDGE = 1,
    /* A vertex where fillet contours could not be joined; code is 0. */
    OCCT_BRIDGE_DIAGNOSTIC_FILLET_VERTEX = 2,
    /*
     * A selected fillet or chamfer edge whose contour fails even when built
     * alone. Chamfers report no faulty contours, and fillets sometimes name
     * none, so failing contours are found by rebuilding each one; code is 0
     * and the name is the OCCT exception the rebuild raised, if any.
     */
    OCCT_BRIDGE_DIAGNOSTIC_ISOLATED_EDGE = 3,
    /* Offset or hollow failure; code is a BRepOffset_Error, shape the input subshape OCCT blamed. */
    OCCT_BRIDGE_DIAGNOSTIC_OFFSET = 4,
    /* A boolean error or warning alert; the name is its OCCT alert key, code is 0. */
    OCCT_BRIDGE_DIAGNOSTIC_BOOLEAN_ALERT = 5,
    /* A subshape of a rejected result that failed validation; code is a BRepCheck_Status. */
    OCCT_BRIDGE_DIAGNOSTIC_INVALID_SUBSHAPE = 6,
    /* Draft failure; code is Draft_ErrorStatus, shape is OCCT's problematic subshape. */
    OCCT_BRIDGE_DIAGNOSTIC_DRAFT = 7,
    /* A face removal error or warning alert (ABI 86); the name is its OCCT
     * alert key, code is 0, and the shape holds the faces it concerns. */
    OCCT_BRIDGE_DIAGNOSTIC_DEFEATURING = 8
};

typedef struct occt_bridge_diagnostic {
    occt_bridge_diagnostic_kind_t kind;
    /* OCCT's enumeration value for the kind; its name is available by index. */
    int32_t code;
    /*
     * Index into the call's selection (fillet or chamfer edges, hollow,
     * draft, removed or offset faces) or boolean operand (0 for left or object, 1 for right or
     * tool) that the diagnostic concerns; -1 when it concerns none.
     */
    int64_t input_index;
    /* Nonzero when the diagnostic names a subshape. */
    int has_shape;
} occt_bridge_diagnostic_t;

typedef struct occt_bridge_session_options {
    int validate_results;
    int heal_invalid_results;
    double boolean_fuzzy_tolerance;
} occt_bridge_session_options_t;

/* ABI and diagnostics. No function allows a C++ exception to cross this boundary. */
OCCT_BRIDGE_API uint32_t occt_bridge_abi_version(void);
OCCT_BRIDGE_API const char* occt_bridge_status_string(occt_bridge_status_t status);

/* Sessions own every shape handle created within them. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_create(
    uint32_t requested_abi_version,
    occt_bridge_session_t** out_session
);
OCCT_BRIDGE_API void occt_bridge_session_destroy(occt_bridge_session_t* session);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_clear(
    occt_bridge_session_t* session
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_shape_count(
    occt_bridge_session_t* session,
    size_t* out_count
);

/* Returns the required byte count including NUL. A NULL/zero buffer is a size query. */
/*
 * Copies newline-separated warnings from the most recent call (boolean
 * warnings, healed results) and returns the required buffer size including
 * the terminator; an empty string means the call raised no warnings.
 */
OCCT_BRIDGE_API size_t occt_bridge_session_last_warnings(
    const occt_bridge_session_t* session,
    char* buffer,
    size_t buffer_capacity
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_get_options(
    occt_bridge_session_t* session,
    occt_bridge_session_options_t* out_options
);
/* Rejects non-flag values, negative or non-finite fuzziness, and healing without validation. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_set_options(
    occt_bridge_session_t* session,
    const occt_bridge_session_options_t* options
);
OCCT_BRIDGE_API size_t occt_bridge_session_last_error(
    const occt_bridge_session_t* session,
    char* buffer,
    size_t buffer_capacity
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_diagnostic_count(
    occt_bridge_session_t* session,
    size_t* out_count
);
/*
 * Reads one diagnostic. When out_shape is not NULL and the diagnostic names
 * a subshape, a new session-owned handle to it is returned (each call makes
 * another); otherwise out_shape receives OCCT_BRIDGE_INVALID_SHAPE_ID. The
 * subshape may belong to the input or to a rejected result.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_session_diagnostic_at(
    occt_bridge_session_t* session,
    size_t index,
    occt_bridge_diagnostic_t* out_diagnostic,
    occt_bridge_shape_id_t* out_shape
);
/*
 * Copies OCCT's name for a diagnostic's code, such as ChFiDS_WalkingFailure,
 * BRepOffset_C0Geometry, BOPAlgo_AlertBOPNotAllowed, or BRepCheck_NotClosed,
 * and returns the required buffer size including the terminator; 0 for an
 * index out of range.
 */
OCCT_BRIDGE_API size_t occt_bridge_session_diagnostic_name(
    const occt_bridge_session_t* session,
    size_t index,
    char* buffer,
    size_t buffer_capacity
);

/* Primitive construction. Sizes must be finite and strictly positive. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_box(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t size,
    occt_bridge_shape_id_t* out_shape
);

/* Axis directions must be finite and nonzero. Radii and heights are positive. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_cylinder(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t axis,
    double radius,
    double height,
    occt_bridge_shape_id_t* out_shape
);

/* Either cone radius may be zero, but not both. Height must be positive. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_cone(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t axis,
    double base_radius,
    double top_radius,
    double height,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_sphere(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t center,
    double radius,
    occt_bridge_shape_id_t* out_shape
);

/* Creates an open or closed wire from connected straight segments. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_polyline_wire(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* points,
    size_t point_count,
    int closed,
    occt_bridge_shape_id_t* out_shape
);

/* A line (kind 0, middle ignored) or circular arc (kind 1, passing through
 * middle). Arc points must be distinct and non-collinear. Segments must be
 * ordered and connected within kernel tolerance. closed is 0 or 1; 1 requires
 * closure, 0 permits open or closed wires. At least one segment is required.
 * This constructs a wire, not necessarily a planar or simple face boundary. */
typedef struct occt_bridge_wire_segment {
    int kind;
    occt_bridge_vec3_t start;
    occt_bridge_vec3_t middle;
    occt_bridge_vec3_t end;
} occt_bridge_wire_segment_t;

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_segment_wire(
    occt_bridge_session_t* session,
    const occt_bridge_wire_segment_t* segments,
    size_t segment_count,
    int closed,
    occt_bridge_shape_id_t* out_shape
);

/* Creates a closed circular wire in the plane described by its normal. */
/* One segment of occt_bridge_create_curve_wire, reading point_count points
 * from `points` starting at first_point: a line (kind 0, 2 points), a circular
 * arc through its middle point (kind 1, 3 points), or a B-spline interpolated
 * through its points in order (kind 2, 2 or more). Spline flags: bit 0 uses
 * start_tangent and bit 1 end_tangent as the curve's end directions (any
 * nonzero length); bit 2 makes it periodic, a smooth closed loop through its
 * points that ends where it starts, with no corner. Kind 3 supplies explicit
 * clamped or periodic control poles and basis buffers below. Kinds 0 and 1 ignore flags.
 * Kind 4 (ABI 63) is an exact elliptical arc from 5 points: center, major
 * vertex, minor vertex (perpendicular semi-axes, either may be longer), start
 * and end on the ellipse within 1e-7. It runs counterclockwise about
 * (major − center) × (minor − center); flag bit 0 makes it clockwise. */
typedef struct occt_bridge_curve_segment {
    int32_t kind;
    int32_t flags;
    size_t first_point;
    size_t point_count;
    occt_bridge_vec3_t start_tangent;
    occt_bridge_vec3_t end_tangent;
    /* Kind 3: explicit B-spline control poles in the point buffer.
     * Degree 1..25, strictly increasing finite distinct knots, positive
     * multiplicities (ends degree+1, interior <=degree), sum = poles+degree+1.
     * Flag bit 2 (4) selects a periodic basis: multiplicities <=degree,
     * first and last equal, sum minus last multiplicity = pole count.
     * Periodic kind 3 must be the sole segment of a closed wire.
     * Flag bit 3 (8) permits non-clamped non-periodic endpoint multiplicities
     * 1..degree+1. Flags 4 and 8 are mutually exclusive.
     * Weights are optional (weight_count 0), or positive finite per-pole.
     * Buffers are borrowed for the call. Other kinds ignore these fields. */
    int32_t degree;
    size_t knot_count;
    const double* knots;
    const int32_t* multiplicities;
    size_t weight_count;
    const double* weights;
} occt_bridge_curve_segment_t;

/* Exact point at a fraction in [0,1] of one edge's finite active parameter
 * domain, following orientation and location. This is not arc length. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_point_at_fraction(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    double fraction, occt_bridge_vec3_t* point);

/* Closest finite point and its oriented normalized parameter on one edge.
 * Includes endpoints; rejects tied distinct parameters (1000-extrema budget).
 * Coincident closed endpoints are one seam, canonicalized to fraction zero.
 * No tangent is required. Outputs reset on failure; queries do not mutate. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_closest_fraction(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t hint, double* fraction, occt_bridge_vec3_t* point);

/* Actual active-domain endpoints and first derivatives of one edge or a
 * one-edge wire, following edge orientation, in located world coordinates.
 * Endpoint derivatives may be zero; no normalization is performed. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_end_data(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t* start, occt_bridge_vec3_t* end,
    occt_bridge_vec3_t* start_tangent, occt_bridge_vec3_t* end_tangent);

/* Like occt_bridge_create_segment_wire, with spline segments. Consecutive
 * segments must meet within kernel tolerance, and consecutive points within a
 * interpolated segment must be distinct; explicit poles may repeat. closed is 0 or 1; 1 requires the last segment to
 * end where the first starts. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_curve_wire(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* points,
    size_t point_count,
    const occt_bridge_curve_segment_t* segments,
    size_t segment_count,
    int closed,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_circle_wire(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t center,
    occt_bridge_vec3_t normal,
    double radius,
    occt_bridge_shape_id_t* out_shape
);

/* Creates a closed elliptical wire; major_radius must be >= minor_radius. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_ellipse_wire(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t center,
    occt_bridge_vec3_t normal,
    double major_radius,
    double minor_radius,
    occt_bridge_shape_id_t* out_shape
);

/* ABI 68: ordered face boundary; index 0 is the outer wire, followed by
 * unique inner wires. Returns an independently owned handle. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_face_boundary(
    occt_bridge_session_t*, occt_bridge_shape_id_t, size_t index, occt_bridge_shape_id_t*);
/* ABI 68: point against a planar trimmed face: 0 outside (including holes
 * and points off its plane), 1 strictly inside, 2 within 1e-7 mm of boundary. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_planar_face_point_state(
    occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t point, int* out_state);

/* Creates a planar face from a closed wire handle. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_face_from_wire(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t wire,
    occt_bridge_shape_id_t* out_shape
);

/* Discover exact bounded cells from coplanar curve wires, splitting crossings.
 * Returns a compound of faces. Empty seeds select all bounded cells; otherwise
 * each seed must be strictly inside one cell; duplicate selections count once.
 * Limits: 1000 wires, 10000 edges, 1000 seeds and 1000 discovered cells.
 * Inputs are unchanged. Plane normal and x axis must be perpendicular. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_discover_planar_regions(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* wires,
    size_t wire_count,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t normal,
    occt_bridge_vec3_t x_axis,
    const occt_bridge_vec3_t* seeds,
    size_t seed_count,
    occt_bridge_shape_id_t* out_shape
);

/* Planar face from a closed outer wire and inner_count closed inner wires on
 * its plane (ABI 60), without booleans. Inner wires are reoriented as holes.
 * Each must lie strictly inside the outer boundary, and holes must neither
 * nest nor come within 1e-7 mm of the boundary or each other. Pairwise checks
 * are bounding-box filtered. The result must be valid with area equal to the
 * outer area minus the hole areas (relative 1e-7). Inputs are unchanged;
 * inner may be NULL when inner_count is 0. At most 10000 inner wires. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_face_with_holes(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t outer,
    const occt_bridge_shape_id_t* inner,
    size_t inner_count,
    occt_bridge_shape_id_t* out_shape
);

/* Closes one valid open wire with a translated reversed copy and straight
 * endpoint bridges. Offset must be finite/nonzero; the boundary must be planar
 * and non-self-intersecting. Records original/translated edge ancestry.
 * Leaves the input unchanged; returns a new planar face handle. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_open_profile_face(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t wire,
    occt_bridge_vec3_t offset,
    occt_bridge_shape_id_t* out_shape
);

/* Extends a straight open chain perpendicular to direction to its first body
 * contact within maximum_length. Direction is normalized. The entire translated
 * chain must meet the first contact; partial contacts and profiles already on
 * or inside the body fail. The body must contain one valid solid. Returns a
 * simple planar closure face with profile ancestry; leaves inputs unchanged. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_open_profile_face_to_next(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t wire,
    occt_bridge_shape_id_t body,
    occt_bridge_vec3_t direction,
    double maximum_length,
    occt_bridge_shape_id_t* out_shape
);

typedef int32_t occt_bridge_sweep_orientation_t;
enum {
    OCCT_BRIDGE_SWEEP_CORRECTED_FRENET = 0, /* Least twist; the usual choice. */
    OCCT_BRIDGE_SWEEP_FRENET = 1,           /* Follows the path's curvature frame. */
    OCCT_BRIDGE_SWEEP_BINORMAL = 2,         /* Keeps the profile's normal-side axis along `binormal`. */
    OCCT_BRIDGE_SWEEP_FIXED = 3             /* Never rotates: every section is parallel. */
};

/* Sweeps a profile along a path, keeping the profile where it is placed
 * relative to the path's start (place it at the path's first point, usually
 * across the path). The profile is a wire or a face with one boundary and no
 * holes; a face or closed wire makes a solid, an open wire a swept surface.
 * The path is an edge or a connected wire; sharp corners are mitered. binormal
 * is used only by OCCT_BRIDGE_SWEEP_BINORMAL. A profile reaching as far from
 * the path start as the path's smallest bend radius fails, since the result
 * would fold through itself; bend radii are exact on lines and arcs and
 * sampled at 64 points per edge elsewhere, and the check is conservative for
 * flat profiles turned edgewise to a bend. Other invalid results also fail.
 * History records the faces generated by each profile edge. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_sweep(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t profile,
    occt_bridge_shape_id_t path,
    occt_bridge_sweep_orientation_t orientation,
    occt_bridge_vec3_t binormal,
    occt_bridge_shape_id_t* out_shape
);

/* How a sweep law (ABI 82) goes from its start value to its end value along
 * the path's length: linearly, or smoothly (3t^2 - 2t^3, level at both
 * ends). */
#define OCCT_BRIDGE_SWEEP_LAW_LINEAR 0
#define OCCT_BRIDGE_SWEEP_LAW_SMOOTH 1

/* An intermediate section of an advanced sweep: a profile (a wire, or a face
 * with one boundary) placed by its author across the path at position, the
 * fraction of the path's length from its start, above 0 and at most 1. */
typedef struct occt_bridge_sweep_section {
    occt_bridge_shape_id_t profile;
    double position;
} occt_bridge_sweep_section_t;

/* Options of an advanced sweep (ABI 82). orientation and binormal are as for
 * occt_bridge_sweep. twist_radians turns the profile about the path by that
 * finite angle from start to end, following twist_law; it needs the
 * corrected-Frenet orientation and a path without sharp corners. end_scale
 * (finite, positive; 1 for none) scales the profile about the path from 1
 * at the start to end_scale at the end, following scale_law. guide, when not
 * OCCT_BRIDGE_INVALID_SHAPE_ID, is an edge or wire running beside the path
 * that turns the profile to keep facing it (replacing orientation and twist,
 * so orientation must be corrected Frenet and twist 0); with guide_scales
 * nonzero the profile is also resized about the path in proportion to the
 * guide's distance from it, keeping a profile that touches the guide at the
 * start touching it (no scale law then). The guide is met by the plane
 * normal to the path at each point, which it must cross. sections (may be null when
 * section_count is 0, at most 100, at increasing positions, the last at 1)
 * are blended smoothly, from the profile at the start through each section
 * to the path's end; they cannot be combined with a scale law or a scaling
 * guide. */
typedef struct occt_bridge_sweep_options {
    occt_bridge_sweep_orientation_t orientation;
    occt_bridge_vec3_t binormal;
    double twist_radians;
    int32_t twist_law;
    double end_scale;
    int32_t scale_law;
    occt_bridge_shape_id_t guide;
    int32_t guide_scales;
    const occt_bridge_sweep_section_t* sections;
    size_t section_count;
} occt_bridge_sweep_options_t;

/* Sweeps profile along path as occt_bridge_sweep does, with the twist, scale,
 * guide and intermediate sections of options (ABI 82). Every profile must be
 * closed
 * or every profile open. The folding check uses each profile's reach (times
 * the largest scale) from the path point where it sits. History records the
 * faces generated by each profile's edges. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_sweep_advanced(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t profile,
    occt_bridge_shape_id_t path,
    const occt_bridge_sweep_options_t* options,
    occt_bridge_shape_id_t* out_shape
);

/* The point and unit tangent (ABI 82) at `fraction` (in [0, 1]) of the length
 * of a path edge or connected wire, measured from its start along its
 * direction, for planes normal to a sweep path. O(path edges) length
 * integration. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_path_station(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t path,
    double fraction,
    occt_bridge_vec3_t* out_point,
    occt_bridge_vec3_t* out_tangent
);

/* A helical wire (ABI 52) about the axis through origin, starting at
 * origin + radius * start_direction (made perpendicular to the axis) and
 * rising pitch along the axis per turn; turns may be fractional (at most
 * 10000). Right-handed unless left_handed is nonzero. The wire has one edge
 * per turn (equal parts for fractional counts), each exactly on its cylinder
 * with a 3D curve within Precision::Confusion(); sweep a
 * profile along it with OCCT_BRIDGE_SWEEP_BINORMAL and the axis as binormal
 * for springs and coils. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_helix_wire(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t axis,
    occt_bridge_vec3_t start_direction,
    double radius,
    double pitch,
    double turns,
    int left_handed,
    occt_bridge_shape_id_t* out_shape
);

/* Extrudes a face along a finite, nonzero direction. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_prism_from_face(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t face,
    occt_bridge_vec3_t direction,
    occt_bridge_shape_id_t* out_shape
);

/* ABI 48: exact bounded face termination. Direction is a finite search travel
 * extending beyond the entire limiting face. Requires a valid planar profile
 * and one valid limiting face. Retains the complete base; partial, coincident,
 * backward or insufficient-search limits return INVALID_GEOMETRY. Records
 * generated profile-edge history and modified limiting-face history. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_prism_until_face(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t profile,
    occt_bridge_vec3_t direction,
    occt_bridge_shape_id_t limiting_face,
    occt_bridge_shape_id_t* out_shape
);

/* ABI 48: nearest strictly positive ray/surface intersection, excluding the
 * origin within 2*OCCT confusion tolerance. Direction is normalized internally;
 * maximum_length and returned length are physical distances. No hit returns
 * INVALID_GEOMETRY; outputs are cleared on failure. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_ray_first_hit(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t direction,
    double maximum_length,
    occt_bridge_vec3_t* out_point,
    double* out_length
);

/* Revolves a face about origin/axis. Axis is finite and nonzero; angle is in
 * radians, finite, nonzero, and within [-2*pi, 2*pi]. Negative angles reverse
 * the sweep. Records generated/modified topology and applies session result
 * validation options. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_revolve_from_face(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t face,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t axis,
    double angle_radians,
    occt_bridge_shape_id_t* out_shape
);

/* Creates a closed planar polygon face and extrudes it along direction. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_polygon_prism(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* points,
    size_t point_count,
    occt_bridge_vec3_t direction,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Legacy compatibility recipe. New application code should use the recipe
 * layer. Builds a faceted natural-stone solid. Bottom and top rings must have the
 * same point count and corresponding winding. The bottom ring must be planar;
 * top points and top_center may have different Z values. bottom_chamfer and
 * top_fillet may be zero to disable those treatments.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_faceted_stone(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* bottom_points,
    const occt_bridge_vec3_t* top_points,
    size_t point_count,
    occt_bridge_vec3_t top_center,
    double bottom_chamfer,
    double top_fillet,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Legacy compatibility recipe. New application code should compose generic
 * primitives in the recipe layer. Builds a wall-mounted torch as separate fixture and flame shapes. wall_anchor
 * is the center of the mounting plate; wall_normal points away from the wall
 * and is projected onto the XY plane. scale must be finite and positive.
 * The returned positional light is located inside the modeled flame.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_wall_torch(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t wall_anchor,
    occt_bridge_vec3_t wall_normal,
    double scale,
    occt_bridge_wall_torch_result_t* out_torch
);

/* Sweeps a circular profile along a connected 3D polyline. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_polyline_tube(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* path_points,
    size_t point_count,
    double radius,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Lofts through two or more closed polygon sections. Points are flattened
 * section-by-section; section_point_counts describes each contiguous section.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_loft(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* points,
    const size_t* section_point_counts,
    size_t section_count,
    int make_solid,
    int ruled,
    occt_bridge_shape_id_t* out_shape
);

/* ABI 49: loft between 2-1000 distinct, valid closed planar wire profiles.
 * Section order defines the transition. Compatibility aligns/splits copies;
 * source geometry and topology are immutable. Flags are 0/1. Records native
 * generated edge/vertex history and applies session result validation. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_loft_from_wires(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* sections,
    size_t section_count,
    int make_solid,
    int ruled,
    occt_bridge_shape_id_t* out_shape
);

/* ABI 79: split an immutable valid closed planar wire at 1-128 distinct
 * family-space boundary points (within 1e-6 mm). Existing vertices are no-ops;
 * off-boundary/ambiguous points and more than 128 resulting edges are rejected.
 * Retains exact curve geometry, traversal, seam and modified wire/edge history. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_partition_profile_wire(
    occt_bridge_session_t* session, occt_bridge_shape_id_t input,
    const occt_bridge_vec3_t* points, size_t point_count,
    occt_bridge_shape_id_t* out_shape);

/* ABI 78: choose a start anchor and/or reverse an immutable closed planar
 * wire (1-128 edges). Anchor must match a unique boundary vertex within 1e-6
 * mm, or lie on a single full periodic edge, whose seam is shifted exactly.
 * A null anchor retains the traversal's default start. Reverse is 0/1.
 * Records modified wire/edge ancestry; source topology is unchanged. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_align_profile_wire(
    occt_bridge_session_t*, occt_bridge_shape_id_t,
    const occt_bridge_vec3_t* start_point, int reverse, occt_bridge_shape_id_t*);

/* ABI 77: cubic Hermite solid loft through 2-64 matching ordered profile
 * wires (<=128 edges, <=100000 section poles). At least one derivative pointer
 * is required. Derivatives are finite nonzero length vectors per station
 * interval, pointing in increasing station order, transverse to the end plane.
 * Each span must progress monotonically; fold-back strengths are rejected.
 * Exact rational section curves are retained; sources are immutable. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_constrained_loft(
    occt_bridge_session_t* session, const occt_bridge_shape_id_t* sections, size_t count,
    const occt_bridge_vec3_t* start_tangent, const occt_bridge_vec3_t* end_tangent,
    occt_bridge_shape_id_t* out_shape);

/*
 * Like occt_bridge_create_loft, but each section is one non-periodic B-spline
 * interpolated through its points and closed back to its first point: smooth
 * everywhere except a corner at the first point (such as an airfoil trailing
 * edge). Consecutive points, including last-to-first, must not coincide.
 * ruled = 1 keeps straight lines between sections; 0 also smooths across them.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_spline_loft(
    occt_bridge_session_t* session,
    const occt_bridge_vec3_t* points,
    const size_t* section_point_counts,
    size_t section_count,
    int make_solid,
    int ruled,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Sews faces and shells whose boundary edges lie within tolerance of each
 * other. Each input may be a face, shell, solid, or compound and must contain
 * at least one face; inputs are not modified. The result is a shell when
 * everything joins and a compound of shells and free faces otherwise.
 * Operation history records modified and deleted vertices, edges, and faces.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_sew(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* shapes,
    size_t shape_count,
    double tolerance,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Builds an outward-oriented solid from a shape containing exactly one
 * closed shell, such as the result of occt_bridge_sew. Open shells, several
 * shells, and invalid results return OCCT_BRIDGE_INVALID_GEOMETRY.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_make_solid(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shell,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Builds a solid from one outer closed shell and zero or more closed shells
 * that bound internal voids. Inputs may be shells or shapes containing shells;
 * the largest enclosed volume is selected as the outer boundary. Every other
 * shell must lie inside it. Open, intersecting, or disjoint boundaries and
 * invalid results return OCCT_BRIDGE_INVALID_GEOMETRY.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_make_solid_from_shells(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* shells,
    size_t shell_count,
    occt_bridge_shape_id_t* out_shape
);

/* Creates a compound without consuming/modifying children, retaining their
 * identity and unioned generated/modified ancestry. Targets are deduplicated.
 * Expected O(child topology + child history records/relations) time and memory. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_compound(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* shapes,
    size_t shape_count,
    occt_bridge_shape_id_t* out_shape
);

/* A cutter through a cylindrical bend (ABI 84): the region of the cylinder of
 * radius `radius` about the axis through `origin` along `axis`, bounded by the
 * closed outline `segments` in developed coordinates, pushed radially from
 * `inner` to `outer` radius. A point (x, y) of a segment lies x along the
 * circumference at `radius` from the `start` direction, turning right-handed
 * about `axis`, and y along `axis` from `origin` (z is ignored). Segments are
 * lines (kind 0) and circular arcs through their middle point (kind 1),
 * connected in order; on the cylinder an arc becomes an exact ellipse in the
 * surface's parameters. `axis` and `start` must be finite, nonzero and
 * perpendicular; 0 < inner < radius < outer; the outline must span less than
 * a full turn. O(segments) faces, sewn into one solid. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_radial_cutter(
    occt_bridge_session_t* session,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t axis,
    occt_bridge_vec3_t start,
    double radius,
    double inner,
    double outer,
    const occt_bridge_wire_segment_t* segments,
    size_t segment_count,
    occt_bridge_shape_id_t* out_shape
);

/* Fuses shapes that meet only along shared faces, or parts of faces, and
 * never cross (ABI 83): OCCT's glue mode, several times faster than a general
 * fuse, then coplanar and coaxial faces and edges merged so the seams between
 * the pieces disappear. shape_count is 2 to 10000. Composed fuse and merge
 * history from every input. Inputs that do cross give an undefined result
 * that usually fails the result checks. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_fuse_glued(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* shapes,
    size_t shape_count,
    occt_bridge_shape_id_t* out_shape
);

/* Boolean operations create new handles and leave both inputs unchanged. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_fuse(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t left,
    occt_bridge_shape_id_t right,
    occt_bridge_shape_id_t* out_shape
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_cut(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t object,
    occt_bridge_shape_id_t tool,
    occt_bridge_shape_id_t* out_shape
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_common(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t left,
    occt_bridge_shape_id_t right,
    occt_bridge_shape_id_t* out_shape
);

/* Selected edges must be descendant edges of shape. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_fillet(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* edges,
    size_t edge_count,
    double radius,
    occt_bridge_shape_id_t* out_shape
);
/*
 * Linear radius evolution along each selected open tangent contour, from
 * OCCT's first spine vertex to its last (not necessarily the selected edge's
 * orientation). Both radii must be finite and positive. Tangent neighbors
 * may be included. Duplicate edges and closed contours are rejected.
 * Inputs are unchanged; validation, healing, and fillet diagnostics/history
 * are the same as for constant-radius fillets.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_variable_fillet(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* edges,
    size_t edge_count,
    double start_radius,
    double end_radius,
    occt_bridge_shape_id_t* out_shape
);
typedef struct occt_bridge_fillet_station {
    double position; /* Relative contour parameter in [0,1]. */
    double radius;
} occt_bridge_fillet_station_t;

/* Interpolates at least two ordered finite radius stations over each selected
 * open contour. Positions must start at 0, end at 1, and strictly increase;
 * radii must be positive. Interpolation is OCCT's smooth law, not piecewise
 * linear interpolation. Spine direction: 0 = kernel order, 1 = reversed order,
 * 2 = start at endpoint nearest finite start_point (ties fail). One law per
 * contour, including tangent neighbors. Duplicate edges/closed contours fail.
 * Inputs, diagnostics/history, validation/healing follow variable_fillet. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_variable_fillet_stations(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* edges,
    size_t edge_count,
    const occt_bridge_fillet_station_t* stations,
    size_t station_count,
    int32_t spine_direction,
    occt_bridge_vec3_t start_point,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_chamfer(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* edges,
    size_t edge_count,
    double distance,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Tapers selected descendant planar/cylindrical/conical faces. Tangential
 * neighbors may also be tapered. The neutral plane is given by origin/normal.
 * Pull direction chooses the side where positive angles remove material;
 * negative angles add material. All vectors must be finite and directions
 * nonzero; 0 < abs(angle_radians) < pi/2. Duplicate selections are rejected.
 * Input is unchanged; result validation and operation history are retained.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_draft(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* faces,
    size_t face_count,
    occt_bridge_vec3_t neutral_origin,
    occt_bridge_vec3_t neutral_normal,
    occt_bridge_vec3_t pull_direction,
    double angle_radians,
    occt_bridge_shape_id_t* out_shape
);

/* Creates a joined skin offset. Offset is signed and nonzero. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_offset(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double offset,
    double tolerance,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Merges adjacent faces lying on the same surface, and edges on the same
 * curve, into single faces and edges: booleans leave a fused shape's coplanar
 * or co-cylindrical regions split along their seams. Surfaces and curves
 * match within linear_tolerance (> 0) and angular_tolerance radians, in
 * (0, pi/2). Records operation history; untouched faces keep their identity.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_unify_same_domain(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double linear_tolerance,
    double angular_tolerance,
    occt_bridge_shape_id_t* out_shape
);

/* Removes selected descendant faces and offsets the remaining skin. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_hollow(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* faces_to_remove,
    size_t face_count,
    double thickness,
    double tolerance,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Direct face edits (ABI 86). Both take a solid (removal also accepts a
 * shape containing solids) and faces of it, record operation history, and validate the result like other
 * modeling operations.
 *
 * occt_bridge_remove_faces deletes the selected faces and closes the gap by
 * extending or trimming the faces around them (OCCT defeaturing): holes,
 * pockets, bosses, fillets and chamfers disappear as if never modeled. A
 * selection OCCT cannot remove completely fails with
 * OCCT_BRIDGE_DIAGNOSTIC_DEFEATURING alerts naming the selected face; the
 * input is never returned partly edited.
 *
 * occt_bridge_offset_faces moves each selected face along its outward normal
 * by its own signed distance (positive adds material; on a hole's wall it
 * shrinks the hole) and re-intersects the faces around it, which keep their
 * surfaces. Distances are finite and nonzero, and a face is selected once.
 * Every face, edge and vertex image of the same type is recorded as
 * modified, so face identity carries through the edit.
 * Failures report OCCT_BRIDGE_DIAGNOSTIC_OFFSET with the selection index.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_remove_faces(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* faces,
    size_t face_count,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_offset_faces(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const occt_bridge_shape_id_t* faces,
    const double* distances,
    size_t face_count,
    double tolerance,
    occt_bridge_shape_id_t* out_shape
);

/* Replaces one planar face of a solid by trimming it to a supplied plane (ABI 87).
 * Only the selected face and its neighbors may change. The replacement must
 * remove the entire selected face while retaining one connected solid.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_replace_planar_face(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape, occt_bridge_shape_id_t face,
    occt_bridge_vec3_t origin, occt_bridge_vec3_t normal, occt_bridge_shape_id_t* out_shape);

/*
 * Thickens a sheet into a solid. The input is a face, a shell, or a compound
 * of them, and contains no solids. thickness is signed and nonzero: positive
 * grows along the face normals. With symmetric nonzero the sheet is first
 * offset by -thickness/2, so the solid spans |thickness|/2 to each side.
 * Sharp edges between faces join by intersection (mitred). History maps each
 * sheet face to its offset face (modified) and each boundary edge to its side
 * wall (generated); with symmetric, through the intermediate offset.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_thicken(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double thickness,
    int symmetric,
    double tolerance,
    occt_bridge_shape_id_t* out_shape
);

/*
 * Transforms create new handles and leave the input shape unchanged.
 * Translation and rotation are rigid: the result shares the input's geometry
 * and differs only by a location, so placed copies cost a handle rather than
 * a deep copy, and their history maps each input subshape to its moved
 * counterpart. Scaling copies geometry.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_translate(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t offset,
    occt_bridge_shape_id_t* out_shape
);
/* ABI 51: reflect across the plane through origin with a finite nonzero normal.
 * Normal magnitude is ignored and normalized without overflow/underflow.
 * Negative-determinant reflection copies native geometry, validates the result
 * and records modified topology; the source remains immutable. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_mirror(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t normal,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_rotate(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t axis_origin,
    occt_bridge_vec3_t axis_direction,
    double angle_radians,
    occt_bridge_shape_id_t* out_shape
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_scale(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t center,
    double factor,
    occt_bridge_shape_id_t* out_shape
);

/* Exact/native sketch profile editing (ABI 47). Inputs are immutable.
 * Trim fractions follow the oriented edge's native parameter interval.
 * Extend continues lines/conics by arc length; splines extend C1 to tangent
 * targets. Join requires ordered connected wires. Offset returns one planar
 * profile or fails explicitly; join 0=round arcs, 1=intersections.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_ellipse_wire_axes(occt_bridge_session_t*, occt_bridge_vec3_t center, occt_bridge_vec3_t normal, occt_bridge_vec3_t major_axis, double major, double minor, occt_bridge_shape_id_t*);
/* Immutable corner edits on open or closed planar wires. Corner must match a remaining
 * internal vertex with two line, circular-arc, ellipse or spline neighbors (ABI 59
 * adds ellipse/spline). Open endpoints and remote neighbor ends stay fixed.
 * Positive sizes; oversize edits, tangent joins and fillets that would leave the
 * bounded neighbors fail without allocating a result. Chamfer distances follow
 * incoming/outgoing wire traversal and use curvilinear abscissa on curves. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_fillet_wire_corner(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t corner, double radius, occt_bridge_shape_id_t*);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_chamfer_wire_corner(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t corner, double incoming, double outgoing, occt_bridge_shape_id_t*);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_trim_curve(occt_bridge_session_t*, occt_bridge_shape_id_t, double first_fraction, double last_fraction, occt_bridge_shape_id_t*);
/* ABI 64: keeps the part of a one-edge curve from `from` to `to` along its
 * traversal. Both points must lie within 1e-6 of the curve. A closed periodic
 * curve (full circle, ellipse, periodic spline) wraps through its seam; an
 * open curve needs `from` before `to`. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_trim_curve_between(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t from, occt_bridge_vec3_t to, occt_bridge_shape_id_t*);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_extend_curve(occt_bridge_session_t*, occt_bridge_shape_id_t, double start, double end, occt_bridge_shape_id_t*);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_join_wires(occt_bridge_session_t*, const occt_bridge_shape_id_t*, size_t, int closed, occt_bridge_shape_id_t*);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_offset_wire(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t normal, double distance, int join, occt_bridge_shape_id_t*);
/* ABI 61: isolated crossings of two finite edges/one-edge wires in XY.
 * Native 2D intersection precision is 1e-9 mm. Line/spline pairs use rational
 * Bernstein roots, accepting stable isolated touches (including even roots).
 * Collinear contacts/overlaps and coefficient/parameter uncertainty fail.
 * Other unresolved native tangent regions/failed solves are errors.
 * No shapes are stored/modified. Line/spline root work is capped at 1000000
 * degree-squared evaluation units per query; no curve sampling is used.
 * Supported curves: lines, circles, ellipses, Bezier/B-spline (degree <=25,
 * <=10000 poles, <=10001 knots, <=10000 span pairs). maximum_points is 1-1000.
 * Query with NULL/0; out_count returns required capacity. A short buffer fails
 * without partial writes. Count is zero on failures except a short buffer.
 * Results are sorted XY with numerical duplicate reports merged at 1e-12 mm.
 * Kernel time depends on the bounded input; this is not a wall-time deadline. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_planar_curve_intersections(
    occt_bridge_session_t* session, occt_bridge_shape_id_t first_id, occt_bridge_shape_id_t second_id,
    size_t maximum_points, occt_bridge_vec3_t* out_points, size_t capacity, size_t* out_count);

/* Nearest point on one bounded edge (or a one-edge wire) and its oriented
 * first derivative, in located world coordinates. Endpoints are candidates;
 * equal-distance ties choose the first candidate deterministically. Rejects
 * zero derivatives and contacts at internal C0 B-spline knots (including a
 * C0 periodic seam). No new shape handles are stored. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_closest_data(
    occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t point,
    occt_bridge_vec3_t* closest, occt_bridge_vec3_t* tangent);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_closest_point(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t point, occt_bridge_vec3_t*);
/* ABI 66: path of the installed scalable font of `family` in `style`
 * (0 regular, 1 bold, 2 italic, 3 bold italic), matched strictly: no
 * substitute family or style. Query the length with a NULL buffer and 0
 * capacity; the buffer must also fit the terminating NUL. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_font_file(occt_bridge_session_t*, const char* family, int style, char* buffer, size_t capacity, size_t* out_length);
/* ABI 66: one line of printable UTF-8 text (at most 1000 characters) as a
 * compound of planar faces with glyph holes. Glyph outlines from the
 * scalable font file are exact lines and Bezier edges; `height` is the em
 * size. The baseline starts at `origin` along `x_axis` with `y_axis` up;
 * align 0 starts, 1 centres and 2 ends the advance width at `origin`.
 * Kerning pairs apply; missing glyphs are errors. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_create_text(occt_bridge_session_t*, const char* utf8, size_t length, const char* font_file, double height, occt_bridge_vec3_t origin, occt_bridge_vec3_t x_axis, occt_bridge_vec3_t y_axis, int align, occt_bridge_shape_id_t* out_shape);
/* ABI 65: curvature vector (curvature times principal normal, zero where
 * straight) of a one-edge curve at its point nearest `point`, ends included.
 * Independent of edge orientation. Undefined tangents are errors. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_curve_curvature_at(occt_bridge_session_t*, occt_bridge_shape_id_t, occt_bridge_vec3_t point, occt_bridge_vec3_t* curvature);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_wire_is_closed(occt_bridge_session_t*, occt_bridge_shape_id_t, int*);

/* Shape inspection and lifetime management. */
/* Creates another session-owned handle to the same immutable OCCT shape. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_duplicate(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_id_t* out_shape
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_type(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t* out_type
);

/* Descendant traversal excludes the input shape itself and removes duplicates. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_subshape_count(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t subshape_type,
    size_t* out_count
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_subshape_at(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t subshape_type,
    size_t index,
    occt_bridge_shape_id_t* out_subshape
);

/* ABI 50: same descendant ordering as subshape_at, retaining parent history
 * filtered to targets in the selected topology. Located histories are expanded
 * on this explicit path. Missing parent history produces a normal subshape.
 * Shares geometry; O(parent topology + history records and targets). */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_subshape_with_history(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t subshape_type,
    size_t index,
    occt_bridge_shape_id_t* out_subshape
);

/* Axis-aligned bounds, enlarged by shape tolerances as OCCT reports them. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_bounds(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_bounds_t* out_bounds
);

/*
 * Axis-aligned bounds that follow the geometry without tolerance enlargement,
 * for measuring lengths such as a box width or a cylinder height.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_exact_bounds(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_bounds_t* out_bounds
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_surface_area(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double* out_area
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_volume(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double* out_volume
);

typedef struct occt_bridge_mass_properties {
    double volume;
    occt_bridge_vec3_t center;
    double inertia[9]; /* Row-major central tensor in model XYZ; unit density. */
    double relative_volume_error; /* OCCT adaptive quadrature error estimate. */
} occt_bridge_mass_properties_t;

typedef struct occt_bridge_distance_result {
    double distance;
    occt_bridge_vec3_t first;
    occt_bridge_vec3_t second;
} occt_bridge_distance_result_t;

/* Valid solid geometry; unit-density volume/center/central inertia. Coordinate
 * units u give volume u^3, center u, and inertia u^5. Uses adaptive BREP surface
 * integration (requested relative volume error 1e-9), without triangulation. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_mass_properties(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_mass_properties_t* out_properties
);

/* Minimum separation in model units and one witness point on each shape.
 * Intersecting/touching/contained shapes have zero separation. Does not
 * distinguish interference from contact; use boolean common volume for that.
 * Uses exact BREP geometry; creates no persistent handles. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_distance(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t first,
    occt_bridge_shape_id_t second,
    occt_bridge_distance_result_t* out_distance
);

/* Volume shared by two valid solid shapes; zero for separation and contact.
 * Uses a non-destructive BREP boolean and adaptive volume integration. No
 * handles are created and both inputs retain their geometry and history. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_overlap_volume(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t first,
    occt_bridge_shape_id_t second,
    double* out_volume
);

/* Uses volume, surface, or linear mass in that order, based on topology. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_center_of_mass(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t* out_center
);

/* Returns the oriented unit normal at the center of a face's UV bounds. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_face_normal(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t face,
    occt_bridge_vec3_t* out_normal
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_face_is_planar(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t face,
    int* out_is_planar
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_length(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    double* out_length
);

/* Succeeds for every edge; out_is_circle determines whether radius is set. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_circle_radius(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    int* out_is_circle,
    double* out_radius
);

/* Returns curvature at the midpoint of the edge's parameter range. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_curvature(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    int* out_is_defined,
    double* out_curvature
);

/* Deterministically samples curvature across the full edge parameter range. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_curvature_range(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    size_t sample_count,
    double* out_minimum_curvature,
    double* out_maximum_curvature
);

/*
 * Computes curvature extrema over the full edge parameter range. The reported
 * minimum and maximum are curvatures of actual edge points; the true extrema
 * lie in [minimum_lower_bound, minimum] and [maximum, maximum_upper_bound].
 * Line and conic edges are evaluated at their analytic critical parameters and
 * report out_is_exact = 1 with coincident bounds. Bezier and B-spline edges,
 * including rational ones, are bounded by adaptive Bernstein subdivision until
 * both gaps are at most relative_tolerance times the maximum curvature, or
 * 1e-10 per model unit if larger (relative_tolerance in (0, 1]). Other curve types, and edges whose curvature
 * is undefined or does not converge, return OCCT_BRIDGE_INVALID_GEOMETRY.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_curvature_extrema(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    double relative_tolerance,
    double* out_minimum,
    double* out_minimum_lower_bound,
    double* out_maximum,
    double* out_maximum_upper_bound,
    int* out_is_exact
);

/*
 * Tests direct topological adjacency within parent. Supported pairs are
 * face/edge incidence, face/face shared edges, and edge/edge shared vertices.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_is_adjacent(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t parent,
    occt_bridge_shape_id_t first,
    occt_bridge_shape_id_t second,
    int* out_is_adjacent
);

/* Tests OCCT topological identity between two session-owned shape handles. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_is_same(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t first,
    occt_bridge_shape_id_t second,
    int* out_is_same
);

/* Tests whether two adjacent faces have recorded G1-or-better continuity. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_faces_are_tangent(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t parent,
    occt_bridge_shape_id_t first_face,
    occt_bridge_shape_id_t second_face,
    int* out_are_tangent
);

/*
 * Tests whether two adjacent faces meet with G1-or-better continuity. A
 * continuity recorded on a shared edge is used as is; a shared edge without
 * one (booleans that create new tangent junctions record none) is measured by
 * sampling surface normals along it, which must agree within
 * angular_tolerance radians, in (0, pi/2).
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_faces_are_tangent_within(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t parent,
    occt_bridge_shape_id_t first_face,
    occt_bridge_shape_id_t second_face,
    double angular_tolerance,
    int* out_are_tangent
);

/*
 * Operation history is attached to derived result handles. Source may be the
 * original input handle or any still-live handle referring to one of its
 * subshapes. Returned history shapes are new handles owned by the session.
 */
/*
 * Returns a new handle sharing result's geometry, retaining direct history and
 * tracing intermediate's sources through result's history. Both inputs remain
 * unchanged. Intermediate must be a direct input to result; both need history.
 * Generated ancestry stays generated through subsequent modifications;
 * modified ancestry followed by generation becomes generated. Deleted sources
 * may still generate topology. Temporary intermediate handles may then be freed.
 */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_compose_history(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t result,
    occt_bridge_shape_id_t intermediate,
    occt_bridge_shape_id_t* out_shape
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_history_count(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t result,
    occt_bridge_shape_id_t source,
    occt_bridge_history_relation_t relation,
    size_t* out_count
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_history_at(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t result,
    occt_bridge_shape_id_t source,
    occt_bridge_history_relation_t relation,
    size_t index,
    occt_bridge_shape_id_t* out_shape
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_history_is_deleted(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t result,
    occt_bridge_shape_id_t source,
    int* out_is_deleted
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_is_valid(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    int* out_is_valid
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_remove(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape
);
/*
 * Releases a handle for automatic cleanup in language bindings. Unlike
 * occt_bridge_shape_remove it ignores unknown or already released handles
 * and leaves the last error, warnings, and diagnostics untouched, so releasing temporaries
 * between a call and reading its diagnostics loses nothing. Never throws;
 * a null session is ignored.
 */
OCCT_BRIDGE_API void occt_bridge_shape_release(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape
);

/* BREP persistence. Paths are UTF-8 on platforms where the filesystem supports it. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_brep_save(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const char* path
);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_brep_load(
    occt_bridge_session_t* session,
    const char* path,
    occt_bridge_shape_id_t* out_shape
);

/* STEP exchange. Geometry and topology are preserved; OCCT session handles,
 * operation history, and application metadata are not part of STEP files.
 * OCCT's STEP translators share process-wide state, so every STEP read and
 * write, from any session or thread, runs under one process-wide lock. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_save(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const char* path
);
/* One placed component of occt_bridge_step_save_assembly. Components whose
 * shapes share underlying geometry and orientation at different locations
 * (such as rigidly placed copies) become one STEP part placed several times;
 * the first component's part_name and color name and color that part.
 * Names are UTF-8. color is sRGB in [0, 1], used when has_color is 1. */
typedef struct occt_bridge_step_component {
    occt_bridge_shape_id_t shape;
    const char* name;
    const char* part_name;
    int32_t has_color;
    double color[3];
} occt_bridge_step_component_t;

/* Writes one named STEP assembly (AP214, via OCCT XCAF) with a named
 * component per entry, placed at its shape's location, referring to shared
 * named and colored parts. out_part_count, if not null, receives the number of
 * distinct parts. Nothing is written on argument errors. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_save_assembly(
    occt_bridge_session_t* session,
    const char* path,
    const char* assembly_name,
    const occt_bridge_step_component_t* components,
    size_t component_count,
    size_t* out_part_count
);

/* Parent index of a top-level occt_bridge_step_node_t. */
#define OCCT_BRIDGE_STEP_ROOT SIZE_MAX

/* One named sub-assembly of occt_bridge_step_save_assembly_tree, placed in
 * its parent by the rigid row-major 3x4 transform [R | t], p' = R p + t, with
 * R a proper rotation (orthonormal within 1e-9, determinant +1). parent is
 * OCCT_BRIDGE_STEP_ROOT or the index of an earlier node. */
typedef struct occt_bridge_step_node {
    const char* name;
    size_t parent;
    double transform[12];
} occt_bridge_step_node_t;

/* A color for one face of a component's part: face indexes the component
 * shape's faces in occt_bridge_shape_subshapes order; color is sRGB in
 * [0, 1]. Components sharing a part share its face colors. */
typedef struct occt_bridge_step_face_color {
    size_t component;
    size_t face;
    double color[3];
} occt_bridge_step_face_color_t;

/* Like occt_bridge_step_save_assembly, with nested sub-assemblies: component
 * i belongs to node component_nodes[i] (OCCT_BRIDGE_STEP_ROOT for the top
 * level; component_nodes may be null when node_count is 0). Shapes stay
 * placed in model coordinates; each component is located relative to its
 * node's accumulated placement, so the file's model-space geometry matches
 * the flat export. Every node must contain a component directly or through
 * its descendants. face_colors (null when face_color_count is 0) color
 * individual part faces over the part color. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_save_assembly_tree(
    occt_bridge_session_t* session,
    const char* path,
    const char* assembly_name,
    const occt_bridge_step_node_t* nodes,
    size_t node_count,
    const occt_bridge_step_component_t* components,
    const size_t* component_nodes,
    size_t component_count,
    const occt_bridge_step_face_color_t* face_colors,
    size_t face_color_count,
    size_t* out_part_count
);

/* Semantic product manufacturing information (ABI 70), written as AP242
 * GD&T by occt_bridge_step_save_assembly_pmi. Every item names faces of one
 * component's part, by index in occt_bridge_shape_subshapes order, so
 * components sharing a part share its PMI. */
typedef struct occt_bridge_step_pmi_faces {
    size_t component;
    const size_t* faces;
    size_t face_count;
} occt_bridge_step_pmi_faces_t;

/* Graphical presentation of a PMI item (ABI 71): polylines in assembly
 * coordinates, written as an AP242 tessellated annotation in the annotation
 * plane through origin with the given unit normal and in-plane x direction.
 * points holds point_count xyz triples; polyline_points[i] (each at least 2)
 * of them, in order, form polyline i, and together use every point. name is
 * nonempty and unique among the export's presentations. */
typedef struct occt_bridge_step_presentation {
    const char* name;
    const double* points;
    size_t point_count;
    const uint32_t* polyline_points;
    size_t polyline_count;
    double origin[3];
    double normal[3];
    double x_direction[3];
} occt_bridge_step_presentation_t;

/* A datum feature labeled with nonempty UTF-8 text such as "A". A label names
 * one datum in the whole file: OCCT's AP242 writer shares one datum entity
 * per label, so labels must be unique across the export. presentation may be
 * null. */
typedef struct occt_bridge_step_datum {
    const char* label;
    occt_bridge_step_pmi_faces_t target;
    const occt_bridge_step_presentation_t* presentation;
} occt_bridge_step_datum_t;

#define OCCT_BRIDGE_DATUM_RFS 0
#define OCCT_BRIDGE_DATUM_MMB 1
#define OCCT_BRIDGE_DATUM_LMB 2

/* One datum of a tolerance's datum reference frame: datum indexes the
 * datums array; compartment is 0 (primary), 1 or 2, and several datums in
 * one compartment form a common datum such as A-B. translation (0 or 1) is
 * the translation modifier. */
typedef struct occt_bridge_step_datum_reference {
    size_t datum;
    uint32_t compartment;
    int32_t boundary;
    int32_t translation;
} occt_bridge_step_datum_reference_t;

#define OCCT_BRIDGE_GDT_STRAIGHTNESS 0
#define OCCT_BRIDGE_GDT_FLATNESS 1
#define OCCT_BRIDGE_GDT_CIRCULARITY 2
#define OCCT_BRIDGE_GDT_CYLINDRICITY 3
#define OCCT_BRIDGE_GDT_PROFILE_LINE 4
#define OCCT_BRIDGE_GDT_PROFILE_SURFACE 5
#define OCCT_BRIDGE_GDT_PARALLELISM 6
#define OCCT_BRIDGE_GDT_PERPENDICULARITY 7
#define OCCT_BRIDGE_GDT_ANGULARITY 8
#define OCCT_BRIDGE_GDT_POSITION 9
#define OCCT_BRIDGE_GDT_CIRCULAR_RUNOUT 10
#define OCCT_BRIDGE_GDT_TOTAL_RUNOUT 11

#define OCCT_BRIDGE_MATERIAL_RFS 0
#define OCCT_BRIDGE_MATERIAL_MMC 1
#define OCCT_BRIDGE_MATERIAL_LMC 2

/* Tolerance modifier bits. */
#define OCCT_BRIDGE_GDT_FREE_STATE 1u
#define OCCT_BRIDGE_GDT_STATISTICAL 2u
#define OCCT_BRIDGE_GDT_TANGENT_PLANE 4u

/* A geometric tolerance of value_mm (finite, positive) on its target faces.
 * diameter (0 or 1) gives a cylindrical zone; projected_mm, when positive,
 * a projected zone of that height (0 for none). datums may be null when
 * datum_count is 0, and presentation may be null. */
typedef struct occt_bridge_step_tolerance {
    occt_bridge_step_pmi_faces_t target;
    int32_t characteristic;
    double value_mm;
    int32_t diameter;
    int32_t material;
    uint32_t modifiers;
    double projected_mm;
    const occt_bridge_step_datum_reference_t* datums;
    size_t datum_count;
    const occt_bridge_step_presentation_t* presentation;
} occt_bridge_step_tolerance_t;

/* Size of a feature of size: a diameter over cylindrical faces of one radius,
 * or a width between exactly two parallel planar faces. */
#define OCCT_BRIDGE_STEP_SIZE_DIAMETER 0
#define OCCT_BRIDGE_STEP_SIZE_WIDTH 1

/* Limits 0 < lower_mm <= upper_mm, both finite. Since ABI 81 a size may
 * have a presentation (null for none), the size dimension drawn in 3D. */
typedef struct occt_bridge_step_size {
    occt_bridge_step_pmi_faces_t target;
    int32_t kind;
    double lower_mm;
    double upper_mm;
    const occt_bridge_step_presentation_t* presentation;
} occt_bridge_step_size_t;

/* Bits of what did not read back from the written file. */
#define OCCT_BRIDGE_PMI_LOST_ITEM 1u
#define OCCT_BRIDGE_PMI_LOST_VALUE 2u
#define OCCT_BRIDGE_PMI_LOST_ZONE 4u
#define OCCT_BRIDGE_PMI_LOST_MATERIAL 8u
#define OCCT_BRIDGE_PMI_LOST_MODIFIERS 16u
#define OCCT_BRIDGE_PMI_LOST_PROJECTED 32u
#define OCCT_BRIDGE_PMI_LOST_DATUMS 64u
/* The item's presentation: no annotation of its name with the same polyline
 * points was read for it. */
#define OCCT_BRIDGE_PMI_LOST_PRESENTATION 128u

/* A clipping plane of a saved view (ABI 75): the view shows the side of the
 * plane through origin that its unit normal points into. */
typedef struct occt_bridge_step_clipping_plane {
    double origin[3];
    double normal[3];
} occt_bridge_step_clipping_plane_t;

/* A saved annotation view (ABI 71): an AP242 camera named name (nonempty,
 * unique among views) looking along direction with up, both finite, nonzero
 * and not parallel, framing every component and presentation in a parallel
 * projection. It shows the datums and tolerances indexed by datums and
 * tolerances (each with a presentation, at most once); the out arrays, each
 * null or one entry per index, get 1 when that item's annotation was not
 * read back in the view. Since ABI 75 a section or clipped view keeps only
 * the region inside all of its clipping_planes (at most 16; may be null when
 * clipping_plane_count is 0). Since ABI 80 a view may show only the parts
 * of the components indexed by parts (each at most once; may be null when
 * part_count is 0, which shows every part). Occurrences of one part share
 * its visibility. Since ABI 81 it also shows the size dimensions indexed by
 * sizes (each with a presentation, at most once; may be null when
 * size_count is 0), and out_sizes_lost, null or one entry per index, gets 1
 * when that size's annotation was not read back in the view. */
typedef struct occt_bridge_step_view {
    const char* name;
    double direction[3];
    double up[3];
    const size_t* datums;
    size_t datum_count;
    const size_t* tolerances;
    size_t tolerance_count;
    uint8_t* out_datums_lost;
    uint8_t* out_tolerances_lost;
    const occt_bridge_step_clipping_plane_t* clipping_planes;
    size_t clipping_plane_count;
    const size_t* parts;
    size_t part_count;
    const size_t* sizes;
    size_t size_count;
    uint8_t* out_sizes_lost;
} occt_bridge_step_view_t;

/* Bits of what of a view did not read back: the whole view (no camera of its
 * name), its camera's direction or up, its clipping planes, or (ABI 80) the
 * parts it shows. */
#define OCCT_BRIDGE_PMI_VIEW_LOST 1u
#define OCCT_BRIDGE_PMI_VIEW_LOST_CAMERA 2u
#define OCCT_BRIDGE_PMI_VIEW_LOST_CLIPPING 4u
#define OCCT_BRIDGE_PMI_VIEW_LOST_PARTS 8u

/* A sign-off on the dataset's release (ABI 76): a role such as "APPROVED",
 * the approver's name and the ISO date YYYY-MM-DD, all nonempty. */
typedef struct occt_bridge_step_approval {
    const char* role;
    const char* name;
    const char* date;
} occt_bridge_step_approval_t;

/* Identification of the exported dataset (ABI 76), written on the root
 * product: identifier as its product ID, authority as its product
 * definition's description (which of the model and a drawing governs), and
 * when released, revision as its product definition formation ID with that
 * revision's description and approvals by people of organization. revision
 * is null or empty for an unreleased dataset, which has no approvals. All
 * text is nonempty where given. out_losses, when not null, gets the
 * OCCT_BRIDGE_DATASET_LOST_* bits of what did not read back. */
typedef struct occt_bridge_step_dataset {
    const char* identifier;
    const char* organization;
    const char* authority;
    const char* revision;
    const char* description;
    const occt_bridge_step_approval_t* approvals;
    size_t approval_count;
    uint32_t* out_losses;
} occt_bridge_step_dataset_t;

#define OCCT_BRIDGE_DATASET_LOST_IDENTIFIER 1u
#define OCCT_BRIDGE_DATASET_LOST_REVISION 2u
#define OCCT_BRIDGE_DATASET_LOST_AUTHORITY 4u
#define OCCT_BRIDGE_DATASET_LOST_APPROVALS 8u

/* PMI to write and, in the out arrays (each null or one entry per item),
 * what reading the file back did not recover: LOST_ITEM when no unclaimed
 * item of the same label, characteristic or size kind on the same faces
 * (matched by part-local area and centroid) was read, otherwise the bits of
 * the properties that differ. */
typedef struct occt_bridge_step_pmi {
    const occt_bridge_step_datum_t* datums;
    size_t datum_count;
    const occt_bridge_step_tolerance_t* tolerances;
    size_t tolerance_count;
    const occt_bridge_step_size_t* sizes;
    size_t size_count;
    uint32_t* out_datum_losses;
    uint32_t* out_tolerance_losses;
    uint32_t* out_size_losses;
    const occt_bridge_step_view_t* views;
    size_t view_count;
    uint32_t* out_view_losses;
    /* May be null (ABI 76). */
    const occt_bridge_step_dataset_t* dataset;
} occt_bridge_step_pmi_t;

/* occt_bridge_step_save_assembly_tree written as AP242 with the semantic
 * GD&T of pmi, then read back with OCCT's AP242 reader to fill pmi's loss
 * arrays. Nothing is written on argument errors. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_save_assembly_pmi(
    occt_bridge_session_t* session,
    const char* path,
    const char* assembly_name,
    const occt_bridge_step_node_t* nodes,
    size_t node_count,
    const occt_bridge_step_component_t* components,
    const size_t* component_nodes,
    size_t component_count,
    const occt_bridge_step_face_color_t* face_colors,
    size_t face_color_count,
    occt_bridge_step_pmi_t* pmi,
    size_t* out_part_count
);

OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_load(
    occt_bridge_session_t* session,
    const char* path,
    occt_bridge_shape_id_t* out_shape
);

/* Reads 1 to 33554432 bytes of STEP data without a filesystem path (ABI 87). */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_step_load_data(
    occt_bridge_session_t* session, const char* data, size_t length, occt_bridge_shape_id_t* out_shape);

/* STL mesh export. Deflections must be finite and positive. `binary` must be
 * 0 for ASCII STL or 1 for binary STL. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_stl_save(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    const char* path,
    double linear_deflection,
    double angular_deflection_radians,
    int binary
);

/* Orthographic hidden-line removal. Direction points toward the viewer;
 * x_axis is the image's rightward axis and must be perpendicular to direction.
 * Output compounds contain visible/hidden sharp, smooth, and outline edges in
 * local XY coordinates (z=0). Inputs are preserved; superimposed edges may remain.
 * Both outputs are required, distinct, and zeroed on failure. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_orthographic_projection(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t origin,
    occt_bridge_vec3_t direction,
    occt_bridge_vec3_t x_axis,
    occt_bridge_shape_id_t* out_visible,
    occt_bridge_shape_id_t* out_hidden
);

/* Exact finite analytic edge data; O(1) time/storage. kind: 0 unsupported,
 * 1 line (origin=start, x_vector=end), 2 circle, 3 ellipse. Conics are
 * origin + x_vector*cos(t) + y_vector*sin(t), in model coordinates.
 * first/last follow topological orientation, so reversed edges descend.
 * Unsupported curves succeed with zero data. Output is zeroed on failure. */
typedef struct {
    int kind;
    occt_bridge_vec3_t origin, x_vector, y_vector;
    double first, last;
} occt_bridge_analytic_curve_t;
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_edge_analytic_curve(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    occt_bridge_analytic_curve_t* out_curve
);

/* Exact adjacent rational Bezier spans for finite standard curves (including
 * parabola, hyperbola, Bezier and B-spline). Poles follow edge orientation;
 * span indices start at zero and increase, with degree = poles per span - 1.
 * Weights are positive. Other/offset curves succeed with zero count.
 * NULL/0 queries count; insufficient capacity reports required count without
 * touching the buffer. Other failures report zero. maximum_poles: 2–1000000.
 * The pole budget bounds returned data, not OCCT conversion workspace. */
typedef struct {
    size_t span_index;
    occt_bridge_vec3_t point;
    double weight;
} occt_bridge_bezier_pole_t;
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_bspline_refine(
    occt_bridge_session_t* session,
    const occt_bridge_bspline_basis_t* basis,
    int32_t action, double knot, int32_t target_degree,
    occt_bridge_bspline_refinement_t* out_result);
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_edge_bezier_poles(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    size_t maximum_poles,
    occt_bridge_bezier_pole_t* out_poles,
    size_t capacity,
    size_t* out_count
);

/* Uniform normalized-parameter samples of a finite edge's exact curve.
 * Output is an approximation for export, not a certified chordal tolerance.
 * Caller provides point_count entries; 2 <= point_count <= 100000.
 * Samples follow the edge's topological orientation. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_edge_sample_points(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t edge,
    size_t point_count,
    occt_bridge_vec3_t* out_points
);

typedef struct {
    double linear_deflection;
    double angular_deflection;
    size_t maximum_triangles;
} occt_bridge_mesh_options_t;

typedef struct {
    /* Zero-based index in shape_subshapes(FACE), not a persistent shape ID. */
    size_t face_index;
    occt_bridge_vec3_t points[3];
} occt_bridge_mesh_triangle_t;

/* Non-destructive tessellation on a private copy. Deflections are absolute
 * model units and radians. Linear deflection must be >= max(1e-7, span*1e-5);
 * angular deflection is [0.01, pi]. maximum_triangles is [1, 1000000].
 * NULL/0 queries required count. Insufficient capacity reports that count;
 * other failures report zero. Caller data changes only on complete success.
 * The triangle limit bounds returned data, not OCCT's meshing workspace.
 * Winding follows oriented faces; disconnected face vertices are not welded. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_surface_mesh(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    occt_bridge_mesh_options_t options,
    occt_bridge_mesh_triangle_t* out_triangles, size_t capacity,
    size_t* out_count
);

/* Resolve candidate subshapes to zero-based unique topology indices in one
 * map traversal. All candidates must belong to the requested topology map.
 * Buffers change only on complete success; count zero accepts NULL buffers. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_subshape_indices(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t type, const occt_bridge_shape_id_t* candidates,
    size_t count, size_t* out_indices
);

/* Index reported by occt_bridge_subshape_lookup for a missing candidate. */
#define OCCT_BRIDGE_NOT_FOUND SIZE_MAX

/* Like occt_bridge_subshape_indices, but a candidate outside the topology map
 * reports OCCT_BRIDGE_NOT_FOUND instead of failing the call, so membership of
 * many candidates costs one map traversal. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_subshape_lookup(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t type, const occt_bridge_shape_id_t* candidates,
    size_t count, size_t* out_indices
);

/* Non-destructive clipping of valid solid geometry by an infinite plane.
 * keep_positive is 1 to retain the normal's side, 0 for the opposite side.
 * The closed result may be empty; original-source history is retained. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_clip_by_plane(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t plane_origin,
    occt_bridge_vec3_t plane_normal,
    int keep_positive,
    occt_bridge_shape_id_t* out_shape
);

/* Unique subshapes in the same order as subshape_at, indexed once per call.
 * Null buffer with capacity 0 queries the required count without handles.
 * Otherwise capacity must fit every result. Insufficient capacity reports the
 * required count and leaves the buffer unchanged; other failures report 0.
 * Success transfers ownership of count independent handles to the caller.
 * On failure no new handles survive. O(topology + count) time/storage. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_subshapes(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_shape_type_t type,
    occt_bridge_shape_id_t* out_shapes,
    size_t capacity,
    size_t* out_count
);

/* Smallest principal radii of one face, signed by its outward normal (the
 * surface normal, reversed for a reversed face). Convex: the face curves away
 * from the outward normal (outside of a cylinder or fillet). Concave: toward it
 * (a bore or inside fillet). INFINITY when the face never curves that way. */
typedef struct occt_bridge_face_radius_bounds {
    double convex_radius;
    double concave_radius;
    occt_bridge_vec3_t convex_point; /* Where convex_radius is attained. */
    occt_bridge_vec3_t concave_point;
    int32_t exact;    /* 1 on planes, cylinders, cones, spheres, tori; 0 sampled. */
    uint32_t samples; /* Evaluated in-face samples; 0 when exact. */
} occt_bridge_face_radius_bounds_t;

/* One entry per unique face, in occt_bridge_shape_subshapes order. Analytic
 * faces are exact: cone radii use the face's v range (0 at an included apex)
 * and tori their stationary latitudes. Other surfaces are sampled on a
 * samples_per_direction^2 UV grid restricted to the face, so a smaller radius
 * between samples can be missed. samples_per_direction is in [2, 1024].
 * Buffer protocol as occt_bridge_shape_subshapes; no handles are created. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_face_radius_bounds(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    uint32_t samples_per_direction,
    occt_bridge_face_radius_bounds_t* out_bounds,
    size_t capacity,
    size_t* out_count
);

/* Range of one face's outward unit normal component along a pull direction
 * (the sine of its signed draft angle), and where each end is attained. */
typedef struct occt_bridge_face_pull_range {
    double minimum;
    double maximum;
    occt_bridge_vec3_t minimum_point;
    occt_bridge_vec3_t maximum_point;
    /* 1 when the range is exact; 2 when it was refined numerically on a
     * freeform face (ABI 85); 0 leaves the face unmeasured. */
    int32_t exact;
} occt_bridge_face_pull_range_t;

/* One entry per unique face, in occt_bridge_shape_subshapes order. Exact on
 * planes, cylinders, and cones (over the face's UV bounds, which a connected
 * face's normal fully sweeps), and on spheres and tori when both extremes
 * over the UV bounds lie on the face. Other faces, and spheres or tori
 * trimmed away from their extremes, report exact = 2 since ABI 85: the
 * extremes over a 33 x 33 on-face lattice of the UV bounds and 65 points per
 * boundary pcurve, each refined by a compass search on the face. A face
 * whose normal is nowhere defined reports exact = 0 and should be measured
 * otherwise (for example on a tessellation). pull_direction need not be unit.
 * Buffer protocol as occt_bridge_shape_subshapes; no handles are created. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_face_pull_ranges(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    occt_bridge_vec3_t pull_direction,
    occt_bridge_face_pull_range_t* out_ranges,
    size_t capacity,
    size_t* out_count
);

typedef int32_t occt_bridge_edge_concavity_t;
enum {
    OCCT_BRIDGE_EDGE_SMOOTH = 0,  /* Adjacent faces meet tangentially. */
    OCCT_BRIDGE_EDGE_CONVEX = 1,  /* Sharp outside corner. */
    OCCT_BRIDGE_EDGE_CONCAVE = 2, /* Sharp inside corner. */
    OCCT_BRIDGE_EDGE_MIXED = 3,   /* Convex along part, concave along part. */
    OCCT_BRIDGE_EDGE_OTHER = 4    /* Free boundary, degenerate, or non-manifold. */
};

/* Classifies each unique edge, in occt_bridge_shape_subshapes order, with
 * OCCT's BRepOffset_Analyse: faces meeting within tangency_radians, in
 * (0, pi/2), are smooth. Buffer protocol as occt_bridge_shape_subshapes. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_shape_edge_concavities(
    occt_bridge_session_t* session,
    occt_bridge_shape_id_t shape,
    double tangency_radians,
    occt_bridge_edge_concavity_t* out_concavities,
    size_t capacity,
    size_t* out_count
);

/* ABI 69: a point's nearest location on several faces. */
typedef struct occt_bridge_face_projection {
    occt_bridge_vec3_t point;  /* Nearest point on the faces, boundaries included. */
    occt_bridge_vec3_t normal; /* Unit normal there along the face's orientation:
                                  out of the material for faces of a solid. */
    double distance;
    uint32_t face;             /* Index into the faces argument. */
} occt_bridge_face_projection_t;

/* ABI 69: projects each of point_count points onto the nearest of face_count
 * faces (1 to 100,000; at most 10,000,000 points), writing one projection per
 * point. Projections inside a face come from the surface, starting from the
 * face's previous parameters; others from an exact point-to-face distance.
 * Faces whose bounding boxes are farther than the best candidate are skipped.
 * A non-finite point, or a nearest location without a defined normal (such as
 * a cone apex), fails the call. No handles are created. */
OCCT_BRIDGE_API occt_bridge_status_t occt_bridge_faces_project_points(
    occt_bridge_session_t* session,
    const occt_bridge_shape_id_t* faces,
    size_t face_count,
    const occt_bridge_vec3_t* points,
    size_t point_count,
    occt_bridge_face_projection_t* out_projections
);

#ifdef __cplusplus
}
#endif

#endif
