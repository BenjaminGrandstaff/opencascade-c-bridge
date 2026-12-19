//! Raw declarations of the C ABI.

use super::*;

pub(crate) const ABI_VERSION: u32 = 87;

#[repr(C)]
#[derive(Default)]
pub(crate) struct RawBezierPole {
    pub(crate) span_index: usize,
    pub(crate) point: RawVec3,
    pub(crate) weight: f64,
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct RawAnalyticCurve {
    pub(crate) kind: c_int,
    pub(crate) origin: RawVec3,
    pub(crate) x_vector: RawVec3,
    pub(crate) y_vector: RawVec3,
    pub(crate) first: f64,
    pub(crate) last: f64,
}

#[repr(C)]
pub(crate) struct RawMeshOptions {
    pub(crate) linear_deflection: f64,
    pub(crate) angular_deflection: f64,
    pub(crate) maximum_triangles: usize,
}

#[repr(C)]
pub(crate) struct RawMeshTriangle {
    pub(crate) face_index: usize,
    pub(crate) points: [RawVec3; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct RawVec3 {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) z: f64,
}

#[repr(C)]
pub(crate) struct RawFilletStation {
    pub(crate) position: f64,
    pub(crate) radius: f64,
}

#[repr(C)]
pub(crate) struct RawWireSegment {
    pub(crate) kind: c_int,
    pub(crate) start: RawVec3,
    pub(crate) middle: RawVec3,
    pub(crate) end: RawVec3,
}

#[repr(C)]
pub(crate) struct RawCurveSegment {
    pub(crate) kind: i32,
    pub(crate) flags: i32,
    pub(crate) first_point: usize,
    pub(crate) point_count: usize,
    pub(crate) start_tangent: RawVec3,
    pub(crate) end_tangent: RawVec3,
    pub(crate) degree: i32,
    pub(crate) knot_count: usize,
    pub(crate) knots: *const f64,
    pub(crate) multiplicities: *const i32,
    pub(crate) weight_count: usize,
    pub(crate) weights: *const f64,
}

#[repr(C)]
pub(crate) struct RawStepComponent {
    pub(crate) shape: RawShapeId,
    pub(crate) name: *const std::os::raw::c_char,
    pub(crate) part_name: *const std::os::raw::c_char,
    pub(crate) has_color: i32,
    pub(crate) color: [f64; 3],
}

#[repr(C)]
pub(crate) struct RawStepFaceColor {
    pub(crate) component: usize,
    pub(crate) face: usize,
    pub(crate) color: [f64; 3],
}

#[repr(C)]
pub(crate) struct RawStepPmiFaces {
    pub(crate) component: usize,
    pub(crate) faces: *const usize,
    pub(crate) face_count: usize,
}

#[repr(C)]
pub(crate) struct RawStepPresentation {
    pub(crate) name: *const std::os::raw::c_char,
    pub(crate) points: *const f64,
    pub(crate) point_count: usize,
    pub(crate) polyline_points: *const u32,
    pub(crate) polyline_count: usize,
    pub(crate) origin: [f64; 3],
    pub(crate) normal: [f64; 3],
    pub(crate) x_direction: [f64; 3],
}

#[repr(C)]
pub(crate) struct RawStepDatum {
    pub(crate) label: *const std::os::raw::c_char,
    pub(crate) target: RawStepPmiFaces,
    pub(crate) presentation: *const RawStepPresentation,
}

#[repr(C)]
pub(crate) struct RawStepDatumReference {
    pub(crate) datum: usize,
    pub(crate) compartment: u32,
    pub(crate) boundary: i32,
    pub(crate) translation: i32,
}

#[repr(C)]
pub(crate) struct RawStepTolerance {
    pub(crate) target: RawStepPmiFaces,
    pub(crate) characteristic: i32,
    pub(crate) value_mm: f64,
    pub(crate) diameter: i32,
    pub(crate) material: i32,
    pub(crate) modifiers: u32,
    pub(crate) projected_mm: f64,
    pub(crate) datums: *const RawStepDatumReference,
    pub(crate) datum_count: usize,
    pub(crate) presentation: *const RawStepPresentation,
}

#[repr(C)]
pub(crate) struct RawStepSize {
    pub(crate) target: RawStepPmiFaces,
    pub(crate) kind: i32,
    pub(crate) lower_mm: f64,
    pub(crate) upper_mm: f64,
    pub(crate) presentation: *const RawStepPresentation,
}

#[repr(C)]
pub(crate) struct RawStepPmi {
    pub(crate) datums: *const RawStepDatum,
    pub(crate) datum_count: usize,
    pub(crate) tolerances: *const RawStepTolerance,
    pub(crate) tolerance_count: usize,
    pub(crate) sizes: *const RawStepSize,
    pub(crate) size_count: usize,
    pub(crate) out_datum_losses: *mut u32,
    pub(crate) out_tolerance_losses: *mut u32,
    pub(crate) out_size_losses: *mut u32,
    pub(crate) views: *const RawStepView,
    pub(crate) view_count: usize,
    pub(crate) out_view_losses: *mut u32,
    pub(crate) dataset: *const RawStepDataset,
}

#[repr(C)]
pub(crate) struct RawStepApproval {
    pub(crate) role: *const std::os::raw::c_char,
    pub(crate) name: *const std::os::raw::c_char,
    pub(crate) date: *const std::os::raw::c_char,
}

#[repr(C)]
pub(crate) struct RawStepDataset {
    pub(crate) identifier: *const std::os::raw::c_char,
    pub(crate) organization: *const std::os::raw::c_char,
    pub(crate) authority: *const std::os::raw::c_char,
    pub(crate) revision: *const std::os::raw::c_char,
    pub(crate) description: *const std::os::raw::c_char,
    pub(crate) approvals: *const RawStepApproval,
    pub(crate) approval_count: usize,
    pub(crate) out_losses: *mut u32,
}

#[repr(C)]
pub(crate) struct RawStepView {
    pub(crate) name: *const std::os::raw::c_char,
    pub(crate) direction: [f64; 3],
    pub(crate) up: [f64; 3],
    pub(crate) datums: *const usize,
    pub(crate) datum_count: usize,
    pub(crate) tolerances: *const usize,
    pub(crate) tolerance_count: usize,
    pub(crate) out_datums_lost: *mut u8,
    pub(crate) out_tolerances_lost: *mut u8,
    pub(crate) clipping_planes: *const RawStepClippingPlane,
    pub(crate) clipping_plane_count: usize,
    pub(crate) parts: *const usize,
    pub(crate) part_count: usize,
    pub(crate) sizes: *const usize,
    pub(crate) size_count: usize,
    pub(crate) out_sizes_lost: *mut u8,
}

#[repr(C)]
pub(crate) struct RawSweepSection {
    pub(crate) profile: RawShapeId,
    pub(crate) position: f64,
}

#[repr(C)]
pub(crate) struct RawSweepOptions {
    pub(crate) orientation: i32,
    pub(crate) binormal: RawVec3,
    pub(crate) twist_radians: f64,
    pub(crate) twist_law: i32,
    pub(crate) end_scale: f64,
    pub(crate) scale_law: i32,
    pub(crate) guide: RawShapeId,
    pub(crate) guide_scales: i32,
    pub(crate) sections: *const RawSweepSection,
    pub(crate) section_count: usize,
}

#[repr(C)]
pub(crate) struct RawStepClippingPlane {
    pub(crate) origin: [f64; 3],
    pub(crate) normal: [f64; 3],
}

#[repr(C)]
pub(crate) struct RawStepNode {
    pub(crate) name: *const std::os::raw::c_char,
    pub(crate) parent: usize,
    pub(crate) transform: [f64; 12],
}

#[repr(C)]
pub(crate) struct RawMassProperties {
    pub(crate) volume: f64,
    pub(crate) center: RawVec3,
    pub(crate) inertia: [f64; 9],
    pub(crate) relative_volume_error: f64,
}

#[repr(C)]
pub(crate) struct RawDistanceResult {
    pub(crate) distance: f64,
    pub(crate) first: RawVec3,
    pub(crate) second: RawVec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawFaceRadiusBounds {
    pub(crate) convex_radius: f64,
    pub(crate) concave_radius: f64,
    pub(crate) convex_point: RawVec3,
    pub(crate) concave_point: RawVec3,
    pub(crate) exact: i32,
    pub(crate) samples: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawFacePullRange {
    pub(crate) minimum: f64,
    pub(crate) maximum: f64,
    pub(crate) minimum_point: RawVec3,
    pub(crate) maximum_point: RawVec3,
    pub(crate) exact: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawFaceProjection {
    pub(crate) point: RawVec3,
    pub(crate) normal: RawVec3,
    pub(crate) distance: f64,
    pub(crate) face: u32,
}

#[repr(C)]
pub(crate) struct RawBounds {
    pub(crate) min: RawVec3,
    pub(crate) max: RawVec3,
}

#[repr(C)]
pub(crate) struct RawLightDesc {
    pub(crate) light_type: c_int,
    pub(crate) position: RawVec3,
    pub(crate) direction: RawVec3,
    pub(crate) color: RawVec3,
    pub(crate) intensity: f64,
    pub(crate) range: f64,
    pub(crate) spot_angle_degrees: f64,
    pub(crate) cast_shadows: c_int,
}

#[repr(C)]
pub(crate) struct RawWallTorchResult {
    pub(crate) fixture_shape: RawShapeId,
    pub(crate) flame_shape: RawShapeId,
    pub(crate) light: RawLightDesc,
}

pub(crate) type RawShapeId = u64;

pub(crate) type RawStatus = c_int;

pub(crate) const OK: RawStatus = 0;

#[link(name = "occt_bridge")]
unsafe extern "C" {
    pub fn occt_bridge_create_ellipse_wire_axes(
        s: *mut c_void,
        center: RawVec3,
        normal: RawVec3,
        major_axis: RawVec3,
        major: f64,
        minor: f64,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_fillet_wire_corner(
        s: *mut c_void,
        shape: u64,
        corner: RawVec3,
        radius: f64,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_chamfer_wire_corner(
        s: *mut c_void,
        shape: u64,
        corner: RawVec3,
        incoming: f64,
        outgoing: f64,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_trim_curve(
        s: *mut c_void,
        shape: u64,
        first: f64,
        last: f64,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_trim_curve_between(
        session: *mut c_void,
        shape: RawShapeId,
        from: RawVec3,
        to: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub fn occt_bridge_curve_curvature_at(
        s: *mut c_void,
        shape: u64,
        point: RawVec3,
        out: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_font_file(
        s: *mut c_void,
        family: *const std::ffi::c_char,
        style: c_int,
        buffer: *mut std::ffi::c_char,
        capacity: usize,
        out_length: *mut usize,
    ) -> i32;
    #[allow(clippy::too_many_arguments)]
    pub fn occt_bridge_create_text(
        s: *mut c_void,
        utf8: *const std::ffi::c_char,
        length: usize,
        font_file: *const std::ffi::c_char,
        height: f64,
        origin: RawVec3,
        x_axis: RawVec3,
        y_axis: RawVec3,
        align: c_int,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_extend_curve(
        s: *mut c_void,
        shape: u64,
        start: f64,
        end: f64,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_join_wires(
        s: *mut c_void,
        shapes: *const u64,
        count: usize,
        closed: i32,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_offset_wire(
        s: *mut c_void,
        shape: u64,
        normal: RawVec3,
        distance: f64,
        join: i32,
        out: *mut u64,
    ) -> i32;
    pub fn occt_bridge_planar_curve_intersections(
        s: *mut c_void,
        first: u64,
        second: u64,
        maximum_points: usize,
        out: *mut RawVec3,
        capacity: usize,
        count: *mut usize,
    ) -> i32;
    pub fn occt_bridge_curve_closest_data(
        s: *mut c_void,
        shape: u64,
        point: RawVec3,
        closest: *mut RawVec3,
        tangent: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_curve_closest_point(
        s: *mut c_void,
        shape: u64,
        point: RawVec3,
        out: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_curve_closest_fraction(
        s: *mut c_void,
        shape: u64,
        hint: RawVec3,
        fraction: *mut f64,
        point: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_curve_point_at_fraction(
        s: *mut c_void,
        shape: u64,
        fraction: f64,
        point: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_path_station(
        s: *mut c_void,
        path: u64,
        fraction: f64,
        point: *mut RawVec3,
        tangent: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_curve_end_data(
        s: *mut c_void,
        shape: u64,
        start: *mut RawVec3,
        end: *mut RawVec3,
        start_tangent: *mut RawVec3,
        end_tangent: *mut RawVec3,
    ) -> i32;
    pub fn occt_bridge_wire_is_closed(s: *mut c_void, shape: u64, out: *mut i32) -> i32;

    pub(crate) fn occt_bridge_subshape_indices(
        session: *mut c_void,
        shape: u64,
        kind: c_int,
        candidates: *const u64,
        count: usize,
        indices: *mut usize,
    ) -> c_int;
    pub(crate) fn occt_bridge_surface_mesh(
        session: *mut c_void,
        shape: u64,
        options: RawMeshOptions,
        triangles: *mut RawMeshTriangle,
        capacity: usize,
        count: *mut usize,
    ) -> c_int;
    pub(crate) fn occt_bridge_shape_subshapes(
        session: *mut c_void,
        shape: RawShapeId,
        kind: c_int,
        out: *mut RawShapeId,
        capacity: usize,
        count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_subshape_lookup(
        session: *mut c_void,
        shape: u64,
        kind: c_int,
        candidates: *const u64,
        count: usize,
        indices: *mut usize,
    ) -> c_int;
    pub(crate) fn occt_bridge_shape_face_radius_bounds(
        session: *mut c_void,
        shape: RawShapeId,
        samples_per_direction: u32,
        out: *mut RawFaceRadiusBounds,
        capacity: usize,
        count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_face_pull_ranges(
        session: *mut c_void,
        shape: RawShapeId,
        pull_direction: RawVec3,
        out: *mut RawFacePullRange,
        capacity: usize,
        count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_concavities(
        session: *mut c_void,
        shape: RawShapeId,
        tangency_radians: f64,
        out: *mut i32,
        capacity: usize,
        count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_clip_by_plane(
        session: *mut c_void,
        shape: RawShapeId,
        origin: RawVec3,
        normal: RawVec3,
        keep_positive: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_orthographic_projection(
        session: *mut c_void,
        shape: RawShapeId,
        origin: RawVec3,
        direction: RawVec3,
        x_axis: RawVec3,
        visible: *mut RawShapeId,
        hidden: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_edge_bezier_poles(
        session: *mut c_void,
        edge: RawShapeId,
        maximum_poles: usize,
        poles: *mut RawBezierPole,
        capacity: usize,
        count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_edge_analytic_curve(
        session: *mut c_void,
        edge: RawShapeId,
        curve: *mut RawAnalyticCurve,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_edge_sample_points(
        session: *mut c_void,
        edge: RawShapeId,
        count: usize,
        points: *mut RawVec3,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_abi_version() -> u32;
    pub(crate) fn occt_bridge_status_string(status: RawStatus) -> *const c_char;
    pub(crate) fn occt_bridge_session_create(version: u32, out: *mut *mut c_void) -> RawStatus;
    pub(crate) fn occt_bridge_session_destroy(session: *mut c_void);
    pub(crate) fn occt_bridge_session_clear(session: *mut c_void) -> RawStatus;
    pub(crate) fn occt_bridge_session_shape_count(
        session: *mut c_void,
        out: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_session_last_error(
        session: *const c_void,
        buffer: *mut c_char,
        capacity: usize,
    ) -> usize;
    pub(crate) fn occt_bridge_session_last_warnings(
        session: *const c_void,
        buffer: *mut c_char,
        capacity: usize,
    ) -> usize;
    pub(crate) fn occt_bridge_session_diagnostic_count(
        session: *mut c_void,
        out: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_session_diagnostic_at(
        session: *mut c_void,
        index: usize,
        out_diagnostic: *mut RawDiagnostic,
        out_shape: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_session_diagnostic_name(
        session: *const c_void,
        index: usize,
        buffer: *mut c_char,
        capacity: usize,
    ) -> usize;
    pub(crate) fn occt_bridge_session_get_options(
        session: *mut c_void,
        out: *mut RawSessionOptions,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_session_set_options(
        session: *mut c_void,
        options: *const RawSessionOptions,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_box(
        session: *mut c_void,
        origin: RawVec3,
        size: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_cylinder(
        session: *mut c_void,
        origin: RawVec3,
        axis: RawVec3,
        radius: f64,
        height: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_cone(
        session: *mut c_void,
        origin: RawVec3,
        axis: RawVec3,
        base_radius: f64,
        top_radius: f64,
        height: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_sphere(
        session: *mut c_void,
        center: RawVec3,
        radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_polyline_wire(
        session: *mut c_void,
        points: *const RawVec3,
        point_count: usize,
        closed: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn occt_bridge_create_radial_cutter(
        session: *mut c_void,
        origin: RawVec3,
        axis: RawVec3,
        start: RawVec3,
        radius: f64,
        inner: f64,
        outer: f64,
        segments: *const RawWireSegment,
        count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_segment_wire(
        session: *mut c_void,
        segments: *const RawWireSegment,
        count: usize,
        closed: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_curve_wire(
        session: *mut c_void,
        points: *const RawVec3,
        point_count: usize,
        segments: *const RawCurveSegment,
        segment_count: usize,
        closed: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_step_save_assembly_tree(
        session: *mut c_void,
        path: *const std::os::raw::c_char,
        assembly_name: *const std::os::raw::c_char,
        nodes: *const RawStepNode,
        node_count: usize,
        components: *const RawStepComponent,
        component_nodes: *const usize,
        component_count: usize,
        face_colors: *const RawStepFaceColor,
        face_color_count: usize,
        out_part_count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_step_save_assembly_pmi(
        session: *mut c_void,
        path: *const std::os::raw::c_char,
        assembly_name: *const std::os::raw::c_char,
        nodes: *const RawStepNode,
        node_count: usize,
        components: *const RawStepComponent,
        component_nodes: *const usize,
        component_count: usize,
        face_colors: *const RawStepFaceColor,
        face_color_count: usize,
        pmi: *mut RawStepPmi,
        out_part_count: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_sweep(
        session: *mut c_void,
        profile: RawShapeId,
        path: RawShapeId,
        orientation: i32,
        binormal: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_sweep_advanced(
        session: *mut c_void,
        profile: RawShapeId,
        path: RawShapeId,
        options: *const RawSweepOptions,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_circle_wire(
        session: *mut c_void,
        center: RawVec3,
        normal: RawVec3,
        radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn occt_bridge_create_helix_wire(
        session: *mut c_void,
        origin: RawVec3,
        axis: RawVec3,
        start_direction: RawVec3,
        radius: f64,
        pitch: f64,
        turns: f64,
        left_handed: i32,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_ellipse_wire(
        session: *mut c_void,
        center: RawVec3,
        normal: RawVec3,
        major_radius: f64,
        minor_radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_face_boundary(
        session: *mut c_void,
        face: RawShapeId,
        index: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_faces_project_points(
        session: *mut c_void,
        faces: *const RawShapeId,
        face_count: usize,
        points: *const RawVec3,
        point_count: usize,
        out: *mut RawFaceProjection,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_planar_face_point_state(
        session: *mut c_void,
        face: RawShapeId,
        point: RawVec3,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_discover_planar_regions(
        session: *mut c_void,
        wires: *const RawShapeId,
        wire_count: usize,
        origin: RawVec3,
        normal: RawVec3,
        x_axis: RawVec3,
        seeds: *const RawVec3,
        seed_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_face_from_wire(
        session: *mut c_void,
        wire: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_face_with_holes(
        session: *mut c_void,
        outer: RawShapeId,
        inner: *const RawShapeId,
        inner_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_prism_from_face(
        session: *mut c_void,
        face: RawShapeId,
        direction: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_prism_until_face(
        session: *mut c_void,
        profile: RawShapeId,
        direction: RawVec3,
        limiting_face: RawShapeId,
        out_shape: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_ray_first_hit(
        session: *mut c_void,
        shape: RawShapeId,
        origin: RawVec3,
        direction: RawVec3,
        maximum_length: f64,
        out_point: *mut RawVec3,
        out_length: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_revolve_from_face(
        session: *mut c_void,
        face: RawShapeId,
        origin: RawVec3,
        axis: RawVec3,
        angle_radians: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_polygon_prism(
        session: *mut c_void,
        points: *const RawVec3,
        point_count: usize,
        direction: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_faceted_stone(
        session: *mut c_void,
        bottom_points: *const RawVec3,
        top_points: *const RawVec3,
        point_count: usize,
        top_center: RawVec3,
        bottom_chamfer: f64,
        top_fillet: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_wall_torch(
        session: *mut c_void,
        wall_anchor: RawVec3,
        wall_normal: RawVec3,
        scale: f64,
        out: *mut RawWallTorchResult,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_polyline_tube(
        session: *mut c_void,
        path_points: *const RawVec3,
        point_count: usize,
        radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_loft(
        session: *mut c_void,
        points: *const RawVec3,
        section_point_counts: *const usize,
        section_count: usize,
        make_solid: c_int,
        ruled: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_partition_profile_wire(
        session: *mut c_void,
        input: RawShapeId,
        points: *const RawVec3,
        point_count: usize,
        out_shape: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_align_profile_wire(
        session: *mut c_void,
        input: RawShapeId,
        start: *const RawVec3,
        reverse: c_int,
        result: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_constrained_loft(
        session: *mut c_void,
        sections: *const RawShapeId,
        count: usize,
        start: *const RawVec3,
        end: *const RawVec3,
        result: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_loft_from_wires(
        session: *mut c_void,
        sections: *const RawShapeId,
        section_count: usize,
        make_solid: c_int,
        ruled: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_spline_loft(
        session: *mut c_void,
        points: *const RawVec3,
        section_point_counts: *const usize,
        section_count: usize,
        make_solid: c_int,
        ruled: c_int,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_sew(
        session: *mut c_void,
        shapes: *const RawShapeId,
        shape_count: usize,
        tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_make_solid(
        session: *mut c_void,
        shell: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_make_solid_from_shells(
        session: *mut c_void,
        shells: *const RawShapeId,
        shell_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_compound(
        session: *mut c_void,
        shapes: *const RawShapeId,
        shape_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_fuse_glued(
        session: *mut c_void,
        shapes: *const RawShapeId,
        shape_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_fuse(
        session: *mut c_void,
        left: RawShapeId,
        right: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_cut(
        session: *mut c_void,
        object: RawShapeId,
        tool: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_common(
        session: *mut c_void,
        left: RawShapeId,
        right: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_fillet(
        session: *mut c_void,
        shape: RawShapeId,
        edges: *const RawShapeId,
        edge_count: usize,
        radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_variable_fillet(
        session: *mut c_void,
        shape: RawShapeId,
        edges: *const RawShapeId,
        edge_count: usize,
        start_radius: f64,
        end_radius: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_variable_fillet_stations(
        session: *mut c_void,
        shape: RawShapeId,
        edges: *const RawShapeId,
        edge_count: usize,
        stations: *const RawFilletStation,
        station_count: usize,
        spine_direction: c_int,
        start_point: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_chamfer(
        session: *mut c_void,
        shape: RawShapeId,
        edges: *const RawShapeId,
        edge_count: usize,
        distance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_unify_same_domain(
        session: *mut c_void,
        shape: RawShapeId,
        linear_tolerance: f64,
        angular_tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_offset(
        session: *mut c_void,
        shape: RawShapeId,
        offset: f64,
        tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_thicken(
        session: *mut c_void,
        shape: RawShapeId,
        thickness: f64,
        symmetric: c_int,
        tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_draft(
        session: *mut c_void,
        shape: RawShapeId,
        faces: *const RawShapeId,
        face_count: usize,
        neutral_origin: RawVec3,
        neutral_normal: RawVec3,
        pull_direction: RawVec3,
        angle_radians: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_hollow(
        session: *mut c_void,
        shape: RawShapeId,
        faces_to_remove: *const RawShapeId,
        face_count: usize,
        thickness: f64,
        tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_remove_faces(
        session: *mut c_void,
        shape: RawShapeId,
        faces: *const RawShapeId,
        face_count: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_offset_faces(
        session: *mut c_void,
        shape: RawShapeId,
        faces: *const RawShapeId,
        distances: *const f64,
        face_count: usize,
        tolerance: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_replace_planar_face(
        session: *mut c_void,
        shape: RawShapeId,
        face: RawShapeId,
        origin: RawVec3,
        normal: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_translate(
        session: *mut c_void,
        shape: RawShapeId,
        offset: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_mirror(
        session: *mut c_void,
        shape: RawShapeId,
        origin: RawVec3,
        normal: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_rotate(
        session: *mut c_void,
        shape: RawShapeId,
        axis_origin: RawVec3,
        axis_direction: RawVec3,
        angle_radians: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_scale(
        session: *mut c_void,
        shape: RawShapeId,
        center: RawVec3,
        factor: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_bounds(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut RawBounds,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_exact_bounds(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut RawBounds,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_duplicate(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_type(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_subshape_count(
        session: *mut c_void,
        shape: RawShapeId,
        subshape_type: c_int,
        out: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_subshape_at(
        session: *mut c_void,
        shape: RawShapeId,
        subshape_type: c_int,
        index: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_subshape_with_history(
        session: *mut c_void,
        shape: RawShapeId,
        subshape_type: c_int,
        index: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_surface_area(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_volume(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_mass_properties(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut RawMassProperties,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_distance(
        session: *mut c_void,
        first: RawShapeId,
        second: RawShapeId,
        out: *mut RawDistanceResult,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_overlap_volume(
        session: *mut c_void,
        first: RawShapeId,
        second: RawShapeId,
        out: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_center_of_mass(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut RawVec3,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_face_normal(
        session: *mut c_void,
        face: RawShapeId,
        out: *mut RawVec3,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_face_is_planar(
        session: *mut c_void,
        face: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_length(
        session: *mut c_void,
        edge: RawShapeId,
        out: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_circle_radius(
        session: *mut c_void,
        edge: RawShapeId,
        out_is_circle: *mut c_int,
        out_radius: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_curvature(
        session: *mut c_void,
        edge: RawShapeId,
        out_is_defined: *mut c_int,
        out_curvature: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_curvature_range(
        session: *mut c_void,
        edge: RawShapeId,
        sample_count: usize,
        out_minimum_curvature: *mut f64,
        out_maximum_curvature: *mut f64,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_edge_curvature_extrema(
        session: *mut c_void,
        edge: RawShapeId,
        relative_tolerance: f64,
        out_minimum: *mut f64,
        out_minimum_lower_bound: *mut f64,
        out_maximum: *mut f64,
        out_maximum_upper_bound: *mut f64,
        out_is_exact: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_is_adjacent(
        session: *mut c_void,
        parent: RawShapeId,
        first: RawShapeId,
        second: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_is_same(
        session: *mut c_void,
        first: RawShapeId,
        second: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_faces_are_tangent(
        session: *mut c_void,
        parent: RawShapeId,
        first_face: RawShapeId,
        second_face: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_faces_are_tangent_within(
        session: *mut c_void,
        parent: RawShapeId,
        first_face: RawShapeId,
        second_face: RawShapeId,
        angular_tolerance: f64,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_open_profile_face_to_next(
        session: *mut c_void,
        wire: RawShapeId,
        body: RawShapeId,
        direction: RawVec3,
        maximum_length: f64,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_create_open_profile_face(
        session: *mut c_void,
        wire: RawShapeId,
        offset: RawVec3,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_compose_history(
        session: *mut c_void,
        result: RawShapeId,
        intermediate: RawShapeId,
        out_shape: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_history_count(
        session: *mut c_void,
        result: RawShapeId,
        source: RawShapeId,
        relation: c_int,
        out: *mut usize,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_history_at(
        session: *mut c_void,
        result: RawShapeId,
        source: RawShapeId,
        relation: c_int,
        index: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_history_is_deleted(
        session: *mut c_void,
        result: RawShapeId,
        source: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_is_valid(
        session: *mut c_void,
        shape: RawShapeId,
        out: *mut c_int,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_shape_remove(session: *mut c_void, shape: RawShapeId) -> RawStatus;
    pub(crate) fn occt_bridge_shape_release(session: *mut c_void, shape: RawShapeId);
    pub(crate) fn occt_bridge_brep_save(
        session: *mut c_void,
        shape: RawShapeId,
        path: *const c_char,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_brep_load(
        session: *mut c_void,
        path: *const c_char,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_step_save(
        session: *mut c_void,
        shape: RawShapeId,
        path: *const c_char,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_step_load(
        session: *mut c_void,
        path: *const c_char,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_step_load_data(
        session: *mut c_void,
        data: *const c_char,
        length: usize,
        out: *mut RawShapeId,
    ) -> RawStatus;
    pub(crate) fn occt_bridge_stl_save(
        session: *mut c_void,
        shape: RawShapeId,
        path: *const c_char,
        linear_deflection: f64,
        angular_deflection_radians: f64,
        binary: c_int,
    ) -> RawStatus;
}

#[repr(C)]
pub(crate) struct RawBSplineBasis {
    pub degree: i32,
    pub periodic: i32,
    pub pole_count: usize,
    pub knot_count: usize,
    pub knots: *const f64,
    pub multiplicities: *const i32,
}
#[repr(C)]
pub(crate) struct RawBSplineRefinement {
    pub degree: i32,
    pub pole_count: usize,
    pub knot_count: usize,
    pub knots: *mut f64,
    pub multiplicities: *mut i32,
    pub coefficients: *mut f64,
    pub knot_capacity: usize,
    pub coefficient_capacity: usize,
}
unsafe extern "C" {
    pub(crate) fn occt_bridge_bspline_refine(
        session: *mut c_void,
        basis: *const RawBSplineBasis,
        action: i32,
        knot: f64,
        target_degree: i32,
        out_result: *mut RawBSplineRefinement,
    ) -> i32;
}
