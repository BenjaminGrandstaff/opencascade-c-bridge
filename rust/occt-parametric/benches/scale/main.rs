//! Scale benchmark suite enforcing the roadmap's scaling requirement.
//!
//! Each case runs at the target sizes (10,000 instances or pattern members,
//! deep clone chains, 50-part solver stacks) and is compared with a time
//! budget. Budgets carry roughly 3-5x headroom over measured release-build
//! times on a developer machine so that ordinary variance does not fail the
//! run while real regressions do. Cases tied to open roadmap items are
//! reported as known gaps; a gap that starts passing is flagged so the
//! roadmap can be updated.
//!
//! Run with `tools/bench/run.sh`. The process exits non-zero when any
//! non-gap case fails.

use occt_bridge::{Session, SessionOptions, ShapeType, Vec3};
use occt_parametric::definition::operations::*;
use occt_parametric::prelude::*;
use occt_parametric::{
    AssemblyRelationship, AssemblyRequirement, AssemblyVerificationRule, AxisAngle,
    ClearanceSeries, CoordinateAxis, DatumDefinition, DatumKind, DatumRef, Dimension, Extremum,
    FaceSelector, FamilyDefinition, FeatureDefinition, FeatureOperation, HoleBottom,
    HoleCatalogSystem, HoleExtent, HoleFinish, InstanceGraph, LengthUnit, ModelDocument,
    ModelError, ModeledThread, ParameterDefinition, ParameterType, ParameterValue, PartInstance,
    PatternRule, Placement, Quantity, RelationKind, RelationshipTolerances, RequirementKind,
    RequirementPriority, ScalarExpr, SketchArc, SketchCircle, SketchConstraint, SketchDefinition,
    SketchLine, SketchPoint, SplitKeep, ThreadHandedness, ThreadSpecification, VectorExpr,
    VectorQuantity, carr_lane_socket_head_v1, carr_lane_tap_drill_v1, iso273_clearance_v1,
};
use std::collections::HashMap;
use std::process::ExitCode;
use std::time::{Duration, Instant};

mod continuous_motion;
mod curve_edits;
mod datum_planes;
mod design_knowledge;
mod direct_edit;
mod draft;
mod drawing;
mod expressions;
mod fasteners;
mod graphs;
mod helix;
mod holes;
mod inspection;
mod loft;
mod memory;
mod mesh;
mod motion;
mod parts_list;
mod pattern_types;
mod persistent;
mod pmi;
mod primitives;
mod releases;
mod requirements;
mod ribs;
mod sheet_metal;
mod sketches;
mod solver;
mod split;
mod step_export;
mod sweep;
mod tangency;
mod textures;
mod thicken;
mod threads;
mod validation;
mod variable_fillet;

use graphs::*;
use holes::*;
use memory::*;
use sketches::*;
use solver::*;
use validation::*;

const PATTERN_MEMBERS: usize = 10_000;

const CLONE_CHAIN_DEPTH: usize = 20_000;

const REGENERATION_ROUNDS: usize = 10;

const REGENERATION_MEMBERS: usize = 1_000;

const VALIDATED_CUTS: usize = 100;

const PLACED_COPIES: usize = 5_000;

/// Rigid placement shares geometry; measured about 0.7 KiB per copy of a
/// 20-hole plate, against about 168 KiB when transforms copied geometry.
const PLACED_COPY_BUDGET_KIB: f64 = 4.0;

/// Largest acceptable slowdown of a boolean chain from result validation.
/// Measured: 1.45x at 25 cuts, 1.53x at 50, 1.57x at 100 (BRepCheck_Analyzer
/// alone took 1.65x, 1.75x, and 1.97x, growing with holes per face).
const VALIDATION_OVERHEAD_LIMIT: f64 = 2.0;

/// Holes drilled into one plate face by a single boolean.
const MANY_HOLES: usize = 400;

/// Largest acceptable slowdown of that boolean from validation. Measured
/// about 1.1x; BRepCheck_Analyzer alone took 1.5x, and its share grows
/// quadratically with holes per face (3.5x of a cut at 400, 5.6x at 800).
const MANY_HOLES_OVERHEAD_LIMIT: f64 = 1.5;

#[derive(Clone, Copy, PartialEq)]
enum Expectation {
    /// Must meet its budget and correctness check.
    Required,
    /// Tied to an open roadmap item; reported but does not fail the run.
    /// Kept for the next measured gap even while no case uses it.
    #[allow(dead_code)]
    KnownGap(&'static str),
}

struct Outcome {
    name: String,
    elapsed: Duration,
    budget: Duration,
    /// Correctness check alongside timing; `Err` explains the failure.
    check: Result<String, String>,
    expectation: Expectation,
}

impl Outcome {
    fn passed(&self) -> bool {
        self.check.is_ok() && self.elapsed <= self.budget
    }
}

fn main() -> ExitCode {
    if std::env::args().any(|arg| arg == "--spline-samples-only") {
        return report(&[spline_sample_queries_case()]);
    }
    if std::env::args().any(|arg| arg == "--curve-edits-only") {
        return report(&[curve_edits::turned_plane_case()]);
    }
    if std::env::args().any(|arg| arg == "--datum-planes-only") {
        return report(&[datum_planes::datum_plane_chain_case()]);
    }
    let definition: &'static FamilyDefinition = Box::leak(Box::new(block()));
    if std::env::args().any(|arg| arg == "--view-parts-only") {
        return report(&[pmi::view_parts_case(definition)]);
    }
    if std::env::args().any(|arg| arg == "--sweeps-only") {
        return report(&[sweep::sweep_case(), sweep::advanced_sweep_case()]);
    }
    if std::env::args().any(|arg| arg == "--sheet-metal-only") {
        return report(&[
            sheet_metal::sheet_case(),
            sheet_metal::edge_flange_case(),
            sheet_metal::bend_cutout_case(),
        ]);
    }
    if std::env::args().any(|arg| arg == "--pmi-only") {
        return report(&[
            pmi::pmi_case(definition, false),
            pmi::pmi_case(definition, true),
            pmi::view_parts_case(definition),
        ]);
    }
    if std::env::args().any(|arg| arg == "--design-knowledge-only") {
        return report(&[
            design_knowledge::exact_wall_case(),
            design_knowledge::freeform_draft_case(),
            design_knowledge::standard_parts_case(),
        ]);
    }
    if std::env::args().any(|arg| arg == "--pattern-types-only") {
        return report(&[pattern_types::pattern_types_case()]);
    }
    if std::env::args().any(|arg| arg == "--fasteners-only") {
        return report(&[fasteners::fastened_joint_case()]);
    }
    if std::env::args().any(|arg| arg == "--direct-edit-only") {
        return report(&[direct_edit::direct_edit_case()]);
    }
    if std::env::args().any(|arg| arg == "--gltf-only") {
        return report(&[
            mesh::gltf_case(definition),
            mesh::gltf_output_case(definition),
            mesh::gltf_parallel_case(definition),
        ]);
    }
    let mut outcomes = Vec::new();
    // First, so freed memory from other cases cannot hide growth.
    outcomes.push(placed_copy_memory());
    outcomes.extend(pattern_cases(definition));
    outcomes.extend(deep_clone_chain(definition));
    outcomes.extend(regeneration_handle_cases(definition));
    outcomes.extend(solver_cases(definition));
    outcomes.push(sketch_solver_case());
    outcomes.push(expressions::function_chain_case());
    outcomes.push(curved_sketch_solver_case());
    outcomes.push(datum_sketch_wire_case());
    outcomes.push(spline_sketch_case());
    outcomes.push(spline_sample_queries_case());
    outcomes.push(large_spline_case());
    outcomes.push(sweep::sweep_case());
    outcomes.push(sweep::advanced_sweep_case());
    outcomes.push(primitives::round_primitive_case(false));
    outcomes.push(primitives::round_primitive_case(true));
    outcomes.push(step_export::step_assembly_case(definition));
    outcomes.push(step_export::step_frames_case(definition));
    outcomes.push(step_export::draw_view_case(definition));
    outcomes.push(pmi::pmi_case(definition, false));
    outcomes.push(pmi::pmi_case(definition, true));
    outcomes.push(pmi::view_parts_case(definition));
    outcomes.push(persistent::persistent_chain_case());
    outcomes.push(persistent::named_reference_case());
    outcomes.push(persistent::feature_colors_case());
    outcomes.push(tangency::measured_tangency_case());
    outcomes.push(tangency::unify_case());
    outcomes.push(tangency::pull_ranges_case());
    outcomes.push(tangency::undercut_case());
    outcomes.push(profile_sweep_case(false));
    outcomes.push(profile_sweep_case(true));
    outcomes.push(hole_features_case());
    outcomes.push(draft::draft_features_case());
    outcomes.push(direct_edit::direct_edit_case());
    outcomes.push(pattern_types::pattern_types_case());
    outcomes.push(fasteners::fastened_joint_case());
    outcomes.push(ribs::rib_features_case(false));
    outcomes.push(ribs::rib_features_case(true));
    outcomes.push(ribs::open_rib_features_case());
    outcomes.push(ribs::next_rib_features_case());
    outcomes.push(variable_fillet::variable_fillet_features_case());
    outcomes.push(variable_fillet::station_fillet_features_case());
    outcomes.extend(motion::assembly_cases(definition));
    outcomes.extend(continuous_motion::continuous_cases(definition));
    outcomes.extend(requirements::requirement_cases(definition));
    outcomes.push(requirements::radius_case());
    outcomes.push(loft::loft_case());
    outcomes.push(requirements::manufacturing_rules_case(definition));
    outcomes.push(design_knowledge::exact_wall_case());
    outcomes.push(design_knowledge::freeform_draft_case());
    outcomes.push(design_knowledge::standard_parts_case());
    outcomes.push(drawing::drawing_case(definition));
    outcomes.push(drawing::assembly_drawing_case(definition));
    for variant in [
        inspection::Inspected::Square,
        inspection::Inspected::Oblique,
        inspection::Inspected::Projected,
        inspection::Inspected::Simulated,
    ] {
        outcomes.push(inspection::inspection_case(definition, variant));
    }
    outcomes.push(inspection::form_case(definition));
    outcomes.push(inspection::runout_case(definition, false, false));
    outcomes.push(inspection::runout_case(definition, false, true));
    outcomes.push(inspection::runout_case(definition, true, false));
    outcomes.push(inspection::datum_shift_case(
        definition,
        inspection::ShiftFrame::Bore,
    ));
    outcomes.push(inspection::datum_shift_case(
        definition,
        inspection::ShiftFrame::Slot,
    ));
    outcomes.push(inspection::datum_shift_case(
        definition,
        inspection::ShiftFrame::AxisSlot,
    ));
    outcomes.push(inspection::datum_shift_case(
        definition,
        inspection::ShiftFrame::Pin,
    ));
    outcomes.push(inspection::coaxial_shift_case(definition, false));
    outcomes.push(inspection::coaxial_shift_case(definition, true));
    outcomes.push(inspection::radial_case(definition));
    outcomes.push(inspection::thread_case(definition));
    outcomes.push(inspection::composite_case(definition, false));
    outcomes.push(inspection::composite_case(definition, true));
    outcomes.push(inspection::profile_case(definition, false));
    outcomes.push(inspection::profile_case(definition, true));
    outcomes.push(inspection::profile_surface_case(definition));
    outcomes.push(inspection::profile_projection_case(definition));
    outcomes.push(inspection::profile_line_case(definition));
    outcomes.push(helix::helix_case());
    outcomes.push(helix::helix_pattern_case(definition));
    outcomes.push(threads::thread_case(definition));
    outcomes.push(threads::tapped_hole_case(definition));
    outcomes.push(threads::thread_runout_case(definition));
    outcomes.push(split::split_plate_case(definition));
    outcomes.push(split::split_edit_case());
    outcomes.push(thicken::thicken_sheet_case());
    outcomes.push(thicken::thicken_edit_case());
    outcomes.push(threads::thread_pattern_case(definition));
    outcomes.push(parts_list::parts_list_case(definition, false));
    outcomes.push(parts_list::parts_list_case(definition, true));
    outcomes.push(parts_list::merged_case(definition));
    outcomes.push(releases::release_case(definition));
    outcomes.push(releases::workflow_case(definition));
    outcomes.push(releases::sheet_set_case(definition));
    outcomes.push(releases::change_case(definition));
    outcomes.push(datum_planes::datum_plane_chain_case());
    outcomes.push(curve_edits::turned_plane_case());
    outcomes.push(textures::texture_case(definition));
    outcomes.push(textures::profile_case(definition));
    outcomes.push(textures::face_case(definition));
    outcomes.push(mesh::gltf_case(definition));
    outcomes.push(mesh::gltf_output_case(definition));
    outcomes.push(mesh::gltf_parallel_case(definition));
    outcomes.push(mesh::manufacturing_case());
    outcomes.push(sheet_metal::sheet_case());
    outcomes.push(sheet_metal::cutout_case());
    outcomes.push(sheet_metal::face_holes_case());
    outcomes.push(sheet_metal::bend_table_case());
    outcomes.push(sheet_metal::edge_flange_case());
    outcomes.push(sheet_metal::bend_cutout_case());
    outcomes.push(clearance_catalog_case());
    outcomes.push(carr_lane_catalog_case());
    outcomes.push(threaded_hole_features_case());
    outcomes.push(entry_hole_features_case(false));
    outcomes.push(relieved_counterbore_case());
    outcomes.push(entry_hole_features_case(true));
    outcomes.push(large_sketch_case(false));
    outcomes.push(large_sketch_case(true));
    outcomes.push(solver_grid(definition));
    outcomes.extend(validation_cases());
    report(&outcomes)
}

// ---- fixtures

fn length(millimeters: f64) -> ParameterValue {
    ParameterValue::Scalar(Quantity::length(millimeters, LengthUnit::Millimeter))
}

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

fn block() -> FamilyDefinition {
    let parameter = |id: &str| ScalarExpr::Parameter(id.into());
    let zero = || ScalarExpr::Literal(Quantity::length(0.0, LengthUnit::Millimeter));
    let half = |id: &str| {
        ScalarExpr::Multiply(
            Box::new(parameter(id)),
            Box::new(ScalarExpr::Literal(Quantity::scalar(0.5))),
        )
    };
    let declare = |id: &str, default| ParameterDefinition {
        id: id.into(),
        parameter_type: ParameterType::Scalar(Dimension::Length),
        default: length(default),
        minimum: Some(Quantity::length(1.0, LengthUnit::Millimeter)),
        maximum: None,
    };
    let datum = |id: &str, kind| DatumDefinition {
        id: id.into(),
        kind,
    };
    let direction = |x, y, z| VectorExpr::Literal(VectorQuantity::scalars(x, y, z));
    let point = |x, y, z| VectorExpr::Components { x, y, z };
    FamilyDefinition {
        history: Default::default(),
        references: Vec::new(),
        feature_colors: Default::default(),
        assumptions: Vec::new(),
        id: "Block".into(),
        version: 1,
        parameters: vec![
            declare("width", 10.0),
            declare("depth", 20.0),
            declare("height", 30.0),
        ],
        derived_parameters: Vec::new(),
        derived_vector_parameters: Vec::new(),
        constraints: Vec::new(),
        features: vec![FeatureDefinition {
            id: "body".into(),
            operation: FeatureOperation::Box(BoxOperation {
                origin: point(zero(), zero(), zero()),
                size: point(parameter("width"), parameter("depth"), parameter("height")),
            }),
        }],
        requirements: Vec::new(),
        datums: vec![
            datum(
                "top",
                DatumKind::Plane {
                    origin: point(zero(), zero(), parameter("height")),
                    normal: direction(0.0, 0.0, 1.0),
                },
            ),
            datum(
                "bottom",
                DatumKind::Plane {
                    origin: point(zero(), zero(), zero()),
                    normal: direction(0.0, 0.0, -1.0),
                },
            ),
            datum(
                "axis",
                DatumKind::Axis {
                    origin: point(half("width"), half("depth"), zero()),
                    direction: direction(0.0, 0.0, 1.0),
                },
            ),
            datum(
                "right",
                DatumKind::Plane {
                    origin: point(parameter("width"), zero(), zero()),
                    normal: direction(1.0, 0.0, 0.0),
                },
            ),
        ],
    }
}

// ---- measurement and reporting

fn failure(message: String) -> ModelError {
    ModelError {
        message,
        diagnostics: Vec::new(),
    }
}

fn timed(
    name: String,
    budget: Duration,
    expectation: Expectation,
    work: impl FnOnce() -> Result<String, ModelError>,
) -> Outcome {
    let start = Instant::now();
    let check = work().map_err(|error| error.to_string());
    Outcome {
        name,
        elapsed: start.elapsed(),
        budget,
        check,
        expectation,
    }
}

fn report(outcomes: &[Outcome]) -> ExitCode {
    let mut failures = 0;
    println!(
        "{:<52} {:>10} {:>10}  status  detail",
        "case", "time", "budget"
    );
    for outcome in outcomes {
        let status = match (outcome.passed(), outcome.expectation) {
            (true, Expectation::Required) => "PASS",
            (false, Expectation::Required) => {
                failures += 1;
                "FAIL"
            }
            (true, Expectation::KnownGap(_)) => "FIXED",
            (false, Expectation::KnownGap(_)) => "GAP",
        };
        let detail = match (&outcome.check, outcome.expectation) {
            (Ok(detail), Expectation::KnownGap(item)) => {
                format!("{detail}; now passes, update {item}")
            }
            (Err(problem), Expectation::KnownGap(item)) => format!("{problem} ({item})"),
            (Ok(detail), Expectation::Required) => detail.clone(),
            (Err(problem), Expectation::Required) => problem.clone(),
        };
        let budget = if outcome.budget == Duration::MAX {
            "-".to_owned()
        } else {
            format!("{:.3}s", outcome.budget.as_secs_f64())
        };
        println!(
            "{:<52} {:>9.3}s {:>10}  {:<6}  {detail}",
            outcome.name,
            outcome.elapsed.as_secs_f64(),
            budget,
            status
        );
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        println!("{failures} case(s) failed their budget or check");
        ExitCode::FAILURE
    }
}
