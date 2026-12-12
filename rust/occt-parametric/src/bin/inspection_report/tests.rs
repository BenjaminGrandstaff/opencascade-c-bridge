use super::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

fn mm(value: f64) -> Quantity {
    Quantity::length(value, LengthUnit::Millimeter)
}
fn point(x: f64, y: f64, z: f64) -> VectorQuantity {
    VectorQuantity::lengths(x, y, z, LengthUnit::Millimeter)
}
fn fixture() -> ModelDocument {
    let family = FamilyDefinition {
        history: Default::default(),
        references: Vec::new(),
        assumptions: Vec::new(),
        feature_colors: Default::default(),
        id: "part".into(),
        version: 1,
        parameters: Vec::new(),
        derived_parameters: Vec::new(),
        derived_vector_parameters: Vec::new(),
        constraints: Vec::new(),
        requirements: Vec::new(),
        datums: [
            ("origin", point(0.0, 0.0, 0.0)),
            ("corner", point(10.0, 20.0, 0.0)),
        ]
        .into_iter()
        .map(|(id, origin)| DatumDefinition {
            id: id.into(),
            kind: DatumKind::Point {
                origin: VectorExpr::Literal(origin),
            },
        })
        .chain([DatumDefinition {
            id: "top".into(),
            kind: DatumKind::Plane {
                origin: VectorExpr::Literal(point(0.0, 0.0, 30.0)),
                normal: VectorExpr::Literal(VectorQuantity::scalars(0.0, 0.0, 1.0)),
            },
        }])
        .collect(),
        features: vec![FeatureDefinition {
            id: "body".into(),
            operation: FeatureOperation::Box(BoxOperation {
                origin: VectorExpr::Literal(point(0.0, 0.0, 0.0)),
                size: VectorExpr::Literal(point(10.0, 20.0, 30.0)),
            }),
        }],
    };
    let mut graph = InstanceGraph::new(&family);
    graph.add_base("part", HashMap::new(), "test").unwrap();
    let mut document = ModelDocument::from_graph(&graph);
    let output = InstanceOutputRef {
        instance: "part".into(),
        output: "body".into(),
    };
    let mut page = DrawingDefinition {
        annotation_views: Vec::new(),
        dataset: None,
        approval_workflow: None,
        id: "page".into(),
        title: "Inspection fixture".into(),
        paper_size_mm: [297.0, 210.0],
        views: vec![DrawingView {
            id: "top".into(),
            outputs: vec![output.clone()],
            origin: point(0.0, 0.0, 0.0),
            direction: VectorQuantity::scalars(0.0, 0.0, 1.0),
            x_axis: VectorQuantity::scalars(1.0, 0.0, 0.0),
            paper_origin_mm: [30.0, 50.0],
            scale: 1.0,
            show_hidden: false,
            kind: DrawingViewKind::Orthographic,
            detail: None,
            hatching: None,
            material_hatching: BTreeMap::new(),
            thread_representation: false,
        }],
        dimensions: Vec::new(),
        notes: Vec::new(),
        guides: Vec::new(),
        sheet: None,
        metadata: BTreeMap::new(),
        datum_features: Vec::new(),
        datum_reference_frames: Vec::new(),
        feature_control_frames: Vec::new(),
        surface_textures: Vec::new(),
        parts_list: None,
        balloons: Vec::new(),
        releases: Vec::new(),
        revision_table: None,
    };
    for (id, tolerance) in [
        (
            "width",
            DimensionTolerance::Symmetric {
                deviation: mm(0.125),
            },
        ),
        ("basic", DimensionTolerance::Basic),
        ("reference", DimensionTolerance::Reference),
        ("none", DimensionTolerance::None),
    ] {
        page.dimensions.push(DrawingDimension {
            id: id.into(),
            view: "top".into(),
            first: DatumRef::new("part", "origin"),
            second: DatumRef::new("part", "corner"),
            direction: DimensionDirection::Horizontal,
            offset_mm: 10.0,
            precision: 3,
            presentation: DimensionPresentation {
                tolerance,
                ..Default::default()
            },
        });
    }
    let attachment = DrawingGdtAttachment {
        view: "top".into(),
        output,
        anchor: DatumRef::new("part", "corner"),
        offset_mm: [30.0, 30.0],
        faces: None,
    };
    for id in ["A", "B", "C"] {
        page.datum_features.push(DrawingDatumFeature {
            targets: Vec::new(),
            id: id.into(),
            label: id.into(),
            feature_of_size: false,
            attachment: attachment.clone(),
            size_kind: None,
            size_limits: None,
        });
    }
    page.datum_reference_frames
        .push(DrawingDatumReferenceFrame {
            id: "ABC".into(),
            datums: ["A", "B", "C"]
                .into_iter()
                .map(|id| DrawingDatumReference {
                    translation: false,
                    datum_feature: id.into(),
                    boundary: DatumMaterialBoundary::Regardless,
                    common_with: Vec::new(),
                })
                .collect(),
        });
    page.feature_control_frames
        .push(DrawingFeatureControlFrame {
            modifiers: Vec::new(),
            projected: None,
            tangent_plane: false,
            pattern: None,
            unequal: None,
            surface: None,
            id: "position".into(),
            attachment,
            characteristic: GeometricCharacteristic::Position,
            tolerance: mm(0.1),
            display_unit: LengthUnit::Millimeter,
            precision: 2,
            zone: GeometricToleranceZone::Diameter,
            material: ToleranceMaterialCondition::Maximum,
            feature_of_size: true,
            datums: Vec::new(),
            refinement: None,
            datum_reference_frame: Some("ABC".into()),
            size_limits: Some(DrawingSizeLimits {
                kind: FeatureOfSizeKind::Internal,
                lower: mm(10.0),
                upper: mm(12.0),
            }),
        });
    let mut flat = page.feature_control_frames[0].clone();
    flat.id = "flat".into();
    flat.attachment.anchor = DatumRef::new("part", "top");
    flat.characteristic = GeometricCharacteristic::Flatness;
    flat.tolerance = mm(0.005);
    flat.zone = GeometricToleranceZone::Characteristic;
    flat.material = ToleranceMaterialCondition::Regardless;
    flat.feature_of_size = false;
    flat.datum_reference_frame = None;
    flat.size_limits = None;
    page.feature_control_frames.push(flat);
    document.drawings.push(page);
    document
}
fn position(size: f64, radial: f64) -> Value {
    json!({"control":"position","size":mm(size),"nominal_axis":{"origin":point(0.0,0.0,0.0),"direction":VectorQuantity::scalars(0.0,0.0,1.0)},"samples":[point(radial,0.0,5.0)]})
}
fn setup() -> Value {
    json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page", "dimensions":[
        {"dimension":"width","value":mm(10.0)}, {"dimension":"width","value":mm(10.25)}, {"dimension":"width","value":mm(9.75)},
        {"dimension":"basic","value":mm(20.0)}, {"dimension":"reference","value":mm(20.0)}, {"dimension":"none","value":mm(20.0)}
    ],"positions":[position(10.0,0.03125),position(10.0,0.0625),position(10.5,0.25)]}]})
}
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "occb-inspection-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn inputs(directory: &Directory, document: &ModelDocument, setup: &Value) -> Vec<OsString> {
    let model = directory.0.join("model.json");
    let source = directory.0.join("measurements.json");
    fs::write(&model, document.to_json_pretty().unwrap()).unwrap();
    fs::write(&source, setup.to_string()).unwrap();
    vec![
        model.into_os_string(),
        source.into_os_string(),
        directory.0.join("report.json").into_os_string(),
    ]
}

#[test]
fn report_preserves_order_units_and_uncontrolled_states_with_violations() {
    let document = fixture();
    let directory = Directory::new();
    let args = inputs(&directory, &document, &setup());

    if let Some(path) = std::env::var_os("OCCB_INSPECTION_QA_DIR") {
        let path = Path::new(&path);
        fs::create_dir_all(path).unwrap();
        fs::write(path.join("model.json"), document.to_json_pretty().unwrap()).unwrap();
        fs::write(path.join("violations.json"), setup().to_string()).unwrap();
        fs::write(path.join("within.json"), json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page","dimensions":[{"dimension":"width","value":mm(10.0)}]}]}).to_string()).unwrap();
    }
    let before = fs::read(&args[0]).unwrap();
    let source = fs::read(&args[1]).unwrap();
    assert!(run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    assert_eq!(result["schema"], "occb-inspection-report-v1");
    assert_eq!(result["model_schema_version"], CURRENT_SCHEMA_VERSION);
    assert_eq!(
        result["summary"],
        json!({"dimensions_within_limits":1,"dimensions_outside_limits":2,"dimensions_without_limits":3,"positions_within_zone":2,"positions_outside_zone":1,"controls_conforming":0,"controls_nonconforming":0,"controls_not_evaluated":0,"controls_indeterminate":0})
    );
    let dimensions = &result["drawings"][0]["dimensions"];
    assert_eq!(dimensions[1]["evaluation"]["deviation"], json!(mm(0.25)));
    assert_eq!(
        dimensions[1]["evaluation"]["limits"]["margin"],
        json!(mm(-0.125))
    );
    assert_eq!(
        dimensions[2]["evaluation"]["disposition"],
        "below_lower_limit"
    );
    assert_eq!(
        dimensions[3]["evaluation"]["disposition"],
        "basic_dimension"
    );
    assert_eq!(
        dimensions[4]["evaluation"]["disposition"],
        "reference_dimension"
    );
    assert_eq!(
        dimensions[5]["evaluation"]["disposition"],
        "no_specified_tolerance"
    );
    assert!(dimensions[3]["evaluation"]["limits"].is_null());
    assert_eq!(
        result["drawings"][0]["positions"][2]["evaluation"]["allowance"]["bonus_mm"],
        0.5
    );
    assert_eq!(fs::read(&args[0]).unwrap(), before);
    assert_eq!(fs::read(&args[1]).unwrap(), source);
    assert!(run(&args).is_err());
    assert!(run(&[]).is_err());
}
#[test]
fn successful_or_informational_measurements_produce_reports_without_failure() {
    let document = fixture();
    for group in [
        json!({"drawing":"page","dimensions":[{"dimension":"width","value":mm(10.0)}]}),
        json!({"drawing":"page","positions":[position(10.5,0.25)]}),
        json!({"drawing":"page","dimensions":[{"dimension":"basic","value":mm(100.0)}]}),
    ] {
        let directory = Directory::new();
        let args = inputs(
            &directory,
            &document,
            &json!({"schema":"occb-inspection-setup-v1","drawings":[group]}),
        );
        assert!(!run(&args).unwrap());
        assert!(Path::new(&args[2]).exists());
    }
}
#[test]
fn invalid_setup_and_measurements_publish_no_report() {
    let document = fixture();
    for case in 0..12 {
        let mut data = setup();
        match case {
            0 => data["schema"] = json!("future"),
            1 => data["drawings"] = json!([]),
            2 => data["drawings"][0]["drawing"] = json!("missing"),
            3 => {
                let copy = data["drawings"][0].clone();
                data["drawings"].as_array_mut().unwrap().push(copy);
            }
            4 => data["drawings"][0] = json!({"drawing":"page"}),
            5 => data["drawings"][0]["dimensions"][0]["dimension"] = json!("missing"),
            6 => data["drawings"][0]["dimensions"][0]["value"] = json!(Quantity::scalar(10.0)),
            7 => data["drawings"][0]["positions"][0]["control"] = json!("missing"),
            8 => data["drawings"][0]["positions"][0]["samples"] = json!([]),
            9 => data["drawings"][0]["positions"][0]["size"] = json!(mm(9.0)),
            10 => data["unexpected"] = json!(true),
            _ => data["drawings"][0]["positions"][0]["nominal_axis"]["unexpected"] = json!(true),
        }
        let directory = Directory::new();
        let args = inputs(&directory, &document, &data);
        assert!(run(&args).is_err(), "case {case}");
        assert!(!Path::new(&args[2]).exists());
    }
}
#[test]
fn positional_batches_resolve_named_frames_once_and_serialize_results() {
    let document = fixture();
    let graph = document.instance_graph().unwrap();
    let measurements: Vec<DrawingPositionMeasurement> =
        serde_json::from_value(json!([position(10.0, 0.0625), position(10.5, 0.25)])).unwrap();
    let results = document.drawings[0]
        .evaluate_position_measurements(&graph, &measurements)
        .unwrap();
    assert!(!results[0].evaluation.samples_within_zone);
    assert!(results[1].evaluation.samples_within_zone);
    assert_eq!(
        serde_json::from_str::<Vec<DrawingPositionMeasurementResult>>(
            &serde_json::to_string(&results).unwrap()
        )
        .unwrap(),
        results
    );
    assert!(
        document.drawings[0]
            .evaluate_position_measurements(&graph, &[])
            .unwrap()
            .is_empty()
    );
    let mut page = document.drawings[0].clone();
    page.datum_reference_frames[0].datums[1].boundary = DatumMaterialBoundary::Maximum;
    assert!(
        page.evaluate_position_measurements(&graph, &measurements)
            .is_err()
    );
}
#[test]
fn measured_points_report_fitted_controls_and_unsupported_ones() {
    let document = fixture();
    let top = |bump: f64| -> Vec<[f64; 3]> {
        let mut points: Vec<[f64; 3]> = (0..=4)
            .flat_map(|i| (0..=4).map(move |j| [2.5 * i as f64, 5.0 * j as f64, 30.0]))
            .collect();
        points.push([5.0, 10.0, 30.0 + bump]);
        points
    };
    let group = |bump: f64| {
        json!({"drawing":"page","points":{"controls":[
            {"id":"flat","points_mm":top(bump)},
            {"id":"position","points_mm":[[1.0,0.0,1.0],[0.0,1.0,1.0],[-1.0,0.0,1.0]]}
        ]}})
    };
    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[group(0.01)]}),
    );
    assert!(run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    let summary = &result["summary"];
    assert_eq!(summary["controls_nonconforming"], 1);
    // Position against point datums is reported, not guessed.
    assert_eq!(summary["controls_not_evaluated"], 1);
    // Controls are listed in drawing order.
    let controls = &result["drawings"][0]["controls"];
    assert_eq!(controls[1]["control"], "flat");
    assert_eq!(controls[1]["result"]["status"], "evaluated");
    assert!(
        (controls[1]["result"]["detail"]["deviation_mm"]
            .as_f64()
            .unwrap()
            - 0.01)
            .abs()
            < 1e-9
    );
    assert_eq!(controls[0]["result"]["status"], "not_evaluated");

    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[group(0.002)]}),
    );
    assert!(!run(&args).unwrap());
    let mut bad = group(0.0);
    bad["points"]["controls"][0]["id"] = json!("missing");
    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[bad]}),
    );
    assert!(run(&args).is_err());
    assert!(!Path::new(&args[2]).exists());
}

#[test]
fn profile_points_carry_nominals_through_the_report() {
    let mut document = fixture();
    let page = &mut document.drawings[0];
    let mut profile = page.feature_control_frames[1].clone();
    profile.id = "profile".into();
    profile.characteristic = GeometricCharacteristic::ProfileSurface;
    profile.tolerance = mm(0.02);
    profile.unequal = Some(mm(0.02));
    page.feature_control_frames.push(profile);
    // Unlocated, the 0.5 mm offset fits away and the 0.004 mm dent stays,
    // well inside the 0.02 zone.
    let points: Vec<[f64; 3]> = (0..=4)
        .flat_map(|i| (0..=4).map(move |j| [2.5 * i as f64, 5.0 * j as f64, 30.5]))
        .chain([[5.0, 10.0, 30.496]])
        .collect();
    let nominals: Vec<Value> = points
        .iter()
        .map(|p| json!({"point_mm":[p[0],p[1],30.0],"normal":[0.0,0.0,2.0]}))
        .collect();
    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page","points":{"controls":[
            {"id":"profile","points_mm":points,"nominals":nominals}
        ]}}]}),
    );
    assert!(!run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    let detail = &result["drawings"][0]["controls"][0]["result"]["detail"];
    assert_eq!(detail["conforms"], true);
    assert!((detail["profile"]["zone_center_mm"].as_f64().unwrap() - 0.01).abs() < 1e-12);
    let low = detail["profile"]["min_deviation_mm"].as_f64().unwrap();
    let high = detail["profile"]["max_deviation_mm"].as_f64().unwrap();
    assert!((high - low - 0.004).abs() < 1e-6, "{detail}");
}

#[test]
fn profile_surfaces_take_nominals_from_the_regenerated_part() {
    let mut document = fixture();
    document.family.references.push(NamedReference {
        name: "top_face".into(),
        target: ReferenceTarget::Faces(FaceSelector::NormalAligned {
            direction: VectorExpr::Literal(VectorQuantity::scalars(0.0, 0.0, 1.0)),
            minimum_dot: ScalarExpr::Literal(Quantity::scalar(0.999)),
        }),
    });
    let page = &mut document.drawings[0];
    let mut profile = page.feature_control_frames[1].clone();
    profile.id = "profile".into();
    profile.characteristic = GeometricCharacteristic::ProfileSurface;
    profile.tolerance = mm(0.02);
    // A point anchor: without the surface the points would have no nominals.
    profile.attachment.anchor = DatumRef::new("part", "corner");
    profile.surface = Some(FaceSelector::Named("top_face".into()));
    page.feature_control_frames.push(profile);
    let points: Vec<[f64; 3]> = (0..=4)
        .flat_map(|i| (0..=4).map(move |j| [2.5 * i as f64, 5.0 * j as f64, 30.5]))
        .chain([[5.0, 10.0, 30.496]])
        .collect();
    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page","points":{"controls":[
            {"id":"profile","points_mm":points}
        ]}}]}),
    );
    assert!(!run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    let detail = &result["drawings"][0]["controls"][0]["result"]["detail"];
    // Free of datums, the 0.5 mm offset fits away and the dent remains.
    assert!(
        (detail["deviation_mm"].as_f64().unwrap() - 0.004).abs() < 1e-6,
        "{detail}"
    );
    assert_eq!(detail["conforms"], true);
}

#[test]
fn guarded_acceptance_counts_indeterminate_controls() {
    let document = fixture();
    // Flatness 0.004 against 0.005 with U = 0.002 cannot be proven.
    let points: Vec<[f64; 3]> = (0..=4)
        .flat_map(|i| (0..=4).map(move |j| [2.5 * i as f64, 5.0 * j as f64, 30.0]))
        .chain([[5.0, 10.0, 30.004]])
        .collect();
    let directory = Directory::new();
    let args = inputs(
        &directory,
        &document,
        &json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page","points":{
            "controls":[{"id":"flat","points_mm":points}],
            "uncertainty":{"expanded_mm":0.002,"rule":"guarded_acceptance"}
        }}]}),
    );
    assert!(run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    assert_eq!(result["summary"]["controls_nonconforming"], 1);
    assert_eq!(result["summary"]["controls_indeterminate"], 1);
    let detail = &result["drawings"][0]["controls"][0]["result"]["detail"];
    assert_eq!(detail["uncertainty_mm"], 0.002);
    assert_eq!(detail["indeterminate"], true);
}

#[test]
fn measured_threads_count_against_their_class_limits() {
    let mut document = fixture();
    let length = |value: f64| ScalarExpr::Literal(mm(value));
    document.family.features.push(FeatureDefinition {
        id: "tapped".into(),
        operation: FeatureOperation::Hole(HoleOperation {
            input: "body".into(),
            position: VectorExpr::Literal(point(5.0, 10.0, 30.0)),
            axis: VectorExpr::Literal(VectorQuantity::scalars(0.0, 0.0, -1.0)),
            diameter: length(0.201 * 25.4),
            extent: HoleExtent::ThroughAll,
            bottom: HoleBottom::Flat,
            finish: HoleFinish::Plain,
            thread: Some(Box::new(ThreadSpecification {
                designation: "1/4-20 UNC-2B".into(),
                nominal_diameter: length(6.35),
                pitch: length(1.27),
                handedness: ThreadHandedness::Right,
                modeled: None,
                unified: Some(UnifiedThreadSpec {
                    series: UnifiedSeries::Unc,
                    class: UnifiedClass::TwoB,
                    rounded_root: false,
                    length_of_engagement: None,
                    strength: None,
                }),
            })),
        }),
    });
    let group = |pitch_in: f64| {
        json!({"schema":"occb-inspection-setup-v1","drawings":[{"drawing":"page","points":{
            "threads":[{"instance":"part","feature":"tapped","pitch_diameter_mm":pitch_in * 25.4}]}}]})
    };
    let directory = Directory::new();
    let args = inputs(&directory, &document, &group(0.2200));
    assert!(!run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    assert_eq!(result["summary"]["threads_conforming"], 1);
    let thread = &result["drawings"][0]["threads"][0];
    assert_eq!(thread["designation"], "1/4-20 UNC-2B");
    assert_eq!(thread["diameters"][0]["diameter"], "pitch");

    let directory = Directory::new();
    let args = inputs(&directory, &document, &group(0.2230));
    assert!(run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    assert_eq!(result["summary"]["threads_nonconforming"], 1);
}

#[test]
fn joint_hole_callouts_take_their_nominal_from_the_measured_joint() {
    // The fastened-lid example with a tolerance on its tapped holes' drill.
    let request: Value = serde_json::from_str(
        &fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tools/model/fastened-lid.request.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut model = request["model"].clone();
    let length = |v: f64| json!({"value": v, "dimension": "length", "unit": "millimeter"});
    let scalar = |v: f64| json!({"value": v, "dimension": "scalar", "unit": null});
    let at = |x: f64| json!({"point": {"origin": {"literal": {"x": length(x), "y": length(10.0), "z": length(28.0)}}}});
    model["family"]["datums"] =
        json!([{"id": "a", "kind": at(10.0)}, {"id": "b", "kind": at(12.1)}]);
    model["drawings"] = json!([{"id": "page", "title": "Joint", "paper_size_mm": [297.0, 210.0],
        "views": [{"id": "top", "outputs": [{"instance": "lid", "output": "assembly"}],
            "origin": {"x": length(0.0), "y": length(0.0), "z": length(28.0)},
            "direction": {"x": scalar(0.0), "y": scalar(0.0), "z": scalar(1.0)},
            "x_axis": {"x": scalar(1.0), "y": scalar(0.0), "z": scalar(0.0)},
            "paper_origin_mm": [30.0, 50.0], "scale": 1.0, "show_hidden": false, "kind": "orthographic"}],
        "dimensions": [{"id": "tap", "view": "top", "first": {"instance": "lid", "datum": "a"},
            "second": {"instance": "lid", "datum": "b"}, "direction": "diameter", "offset_mm": 10.0, "precision": 3,
            "presentation": {"tolerance": {"limits": {"lower": length(4.15), "upper": length(4.3)}},
                "hole": {"instance": "lid", "output": "base_drilled"}}}],
        "notes": []}]);
    let document = ModelDocument::from_json(&model.to_string()).unwrap();
    let directory = Directory::new();
    let setup = json!({"schema": "occb-inspection-setup-v1", "drawings": [{"drawing": "page",
        "dimensions": [{"dimension": "tap", "value": mm(4.25)}, {"dimension": "tap", "value": mm(4.35)}]}]});
    let args = inputs(&directory, &document, &setup);
    // 4.35 mm is past the 4.30 mm limit around the measured 4.2 mm drill.
    assert!(run(&args).unwrap());
    let result: Value = serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap();
    let dimensions = &result["drawings"][0]["dimensions"];
    assert_eq!(
        dimensions[0]["evaluation"]["nominal"],
        json!(mm(4.2)),
        "{dimensions}"
    );
    assert_eq!(
        result["summary"]["dimensions_within_limits"], 1,
        "{}",
        result["summary"]
    );
    assert_eq!(result["summary"]["dimensions_outside_limits"], 1);
}
