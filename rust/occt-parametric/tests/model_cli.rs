use occt_bridge::{Session, Vec3};
use occt_parametric::{
    AssemblyDatums, CollisionOptions, DrawingDefinition, InstanceGraphRegeneration,
    InstanceOutputRef, LengthUnit, ModelDocument, Placement, VectorExpr, VectorQuantity,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "occt-model-stdin-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn submit(flags: &[&str], request: &str, destination: &Path) -> (bool, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_occt-model"))
        .args(flags)
        .arg("-")
        .arg(destination)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    let report = serde_json::from_str(stderr.lines().last().unwrap_or_default())
        .unwrap_or_else(|error| panic!("invalid CLI report: {error}\n{stderr}"));
    (output.status.success(), report)
}

fn query(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_occt-model"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{:?}: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn external_client_can_discover_operations_and_request_schemas() {
    let capabilities = query(&["--capabilities"]);
    assert_eq!(capabilities["schema"], "occb-model-capabilities-v1");
    assert_eq!(capabilities["stdin_argument"], "-");
    assert_eq!(capabilities["report_stream"], "stderr");
    let operations = capabilities["operations"].as_object().unwrap();
    assert_eq!(operations.len(), 7);
    assert_eq!(operations["build"]["args"], json!([]));
    assert_eq!(operations["inspect"]["destination"], "file");
    assert_eq!(operations["preview_edit"]["request_schema"], "edit");
    assert_eq!(operations["import_dxf"]["args"], json!(["--import-dxf"]));
    let names = capabilities["schema_names"].as_array().unwrap();
    for operation in operations.values() {
        assert!(names.contains(&operation["request_schema"]));
    }
    for name in names {
        assert!(query(&["--schema", name.as_str().unwrap()])["$schema"].is_string());
    }
    assert_eq!(operations["import_step"]["args"], json!(["--import-step"]));
    let step = query(&["--schema", "step_import"]);
    assert_eq!(step["properties"]["schema"]["const"], "occb-step-import-v1");
    let model = query(&["--schema", "model"]);
    assert_eq!(
        model["properties"]["schema_version"]["const"],
        capabilities["model_schema_version"]
    );
    let dxf = query(&["--schema", "dxf_import"]);
    assert_eq!(dxf["properties"]["schema"]["const"], "occb-dxf-import-v1");
    assert_eq!(dxf["properties"]["feature_id"]["minLength"], 1);
}

#[test]
fn external_client_inspects_builds_and_recovers_from_rejection() {
    let workspace = Workspace::new();
    let mut request: Value =
        serde_json::from_str(include_str!("../../../tools/model/bracket.request.json")).unwrap();
    let inspection = json!({
        "schema": "occb-model-inspection-v1",
        "model": request["model"],
        "instance": "bracket"
    });
    let inspection_path = workspace.0.join("inspection.json");
    let (ok, report) = submit(&["--inspect"], &inspection.to_string(), &inspection_path);
    assert!(ok, "{report}");
    assert_eq!(report["status"], "inspected");
    assert!(inspection_path.is_file());

    let edit = |thickness| {
        json!([{
            "instance": "bracket",
            "parameter": "thickness",
            "value": {"scalar": {"value": thickness, "dimension": "length", "unit": "millimeter"}}
        }])
    };
    request["edits"] = edit(1.0);
    let rejected = workspace.0.join("rejected");
    let (ok, report) = submit(&[], &request.to_string(), &rejected);
    assert!(!ok);
    assert_eq!(report["schema"], "occb-model-report-v1");
    assert_eq!(report["required_failures"], json!(["bracket/wall"]));
    assert!(!rejected.exists());

    request["edits"] = edit(5.0);
    let accepted = workspace.0.join("accepted");
    let (ok, report) = submit(&[], &request.to_string(), &accepted);
    assert!(ok, "{report}");
    assert_eq!(report["status"], "built");
    let checks = report["verification"].as_array().unwrap();
    assert_eq!(checks.len(), 2);
    assert!(checks.iter().all(|check| check["status"] == "passed"));
    let saved: Value =
        serde_json::from_slice(&fs::read(accepted.join("report.json")).unwrap()).unwrap();
    assert_eq!(saved, report);
    for kind in ["model", "step"] {
        let artifact = report["artifacts"][kind].as_str().unwrap();
        assert!(accepted.join(artifact).is_file());
    }

    for flag in ["--edit", "--preview-edit", "--visualize", "--import-dxf"] {
        let destination = workspace.0.join("malformed");
        let (ok, report) = submit(&[flag], "{", &destination);
        assert!(!ok);
        assert_eq!(report["schema"], "occb-model-report-v1");
        assert_eq!(report["stage"], "request");
        assert!(!destination.exists());
    }
}

fn supplier_step(path: &Path, bottom: f64, height: f64) -> Value {
    let session = Session::new().unwrap();
    let housing = session
        .create_box(Vec3::new(0.0, 0.0, bottom), Vec3::new(40.0, 30.0, height))
        .unwrap();
    session.save_step(&housing, path).unwrap();
    let step = fs::read_to_string(path).unwrap();
    fs::remove_file(path).unwrap();
    json!({"id": "source", "operation": {"step_solid": {"step": step}}})
}

fn point(x: f64, y: f64, z: f64) -> Value {
    let mm =
        |value| json!({"literal": {"value": value, "dimension": "length", "unit": "millimeter"}});
    json!({"components": {"x": mm(x), "y": mm(y), "z": mm(z)}})
}

#[test]
fn imported_step_mounting_face_rebuilds_and_reports_a_broken_reference() {
    let workspace = Workspace::new();
    let source_path = workspace.0.join("vendor.step");
    let source = supplier_step(&source_path, 0.0, 20.0);
    let import_request = json!({
        "schema": "occb-step-import-v1",
        "part_id": "bracket",
        "step": source["operation"]["step_solid"]["step"]
    });
    let imported = workspace.0.join("imported.json");
    let (ok, report) = submit(&["--import-step"], &import_request.to_string(), &imported);
    assert!(ok, "{report}");
    assert_eq!(report["schema"], "occb-step-import-report-v1");
    assert_eq!(report["output"], "source");
    assert!((report["volume_mm3"].as_f64().unwrap() - 24000.0).abs() < 1e-6);
    let original = fs::read_to_string(&imported).unwrap();
    let mut model: Value = serde_json::from_str(&original).unwrap();
    assert_eq!(model["family"]["features"][0], source);

    let (ok, report) = submit(&["--import-step"], &import_request.to_string(), &imported);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "publication");
    assert_eq!(fs::read_to_string(imported).unwrap(), original);

    let mut corrupt = import_request;
    corrupt["step"] = json!("not STEP data");
    let corrupt_path = workspace.0.join("corrupt.json");
    let (ok, report) = submit(&["--import-step"], &corrupt.to_string(), &corrupt_path);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "import");
    assert!(!corrupt_path.exists());

    let anchor = json!({"nearest_center": {
        "target": point(20.0, 15.0, 20.0),
        "maximum_distance": {"literal": {"value": 0.01, "dimension": "length", "unit": "millimeter"}}
    }});
    model["family"]["references"] = json!([{"name":"mount", "target":{"faces":anchor}}]);
    model["family"]["features"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "machined",
            "operation": {"replace_planar_face": {
                "input": "source",
                "face": anchor,
                "origin": point(0.0, 0.0, 15.0),
                "normal": VectorExpr::Literal(VectorQuantity::scalars(-0.1, 0.0, 1.0))
            }}
        }));
    let request = json!({
        "schema": "occb-model-request-v1",
        "model": model,
        "outputs": [{"instance": "bracket", "output": "machined"}],
        "preview": false
    });
    let accepted = workspace.0.join("accepted");
    let (ok, report) = submit(&[], &request.to_string(), &accepted);
    assert!(ok, "{report}");
    assert!((report["outputs"][0]["volume_mm3"].as_f64().unwrap() - 20400.0).abs() < 1e-6);
    assert!(accepted.join("parts.step").is_file());

    let saved_path = accepted.join("model.json");
    let saved = fs::read_to_string(&saved_path).unwrap();
    let model: Value = serde_json::from_str(&saved).unwrap();
    let inspection = json!({
        "schema": "occb-model-inspection-v1",
        "model": model,
        "instance": "bracket",
        "output": "machined",
        "face_selector": {"persistent": {"feature": "source", "select": anchor}}
    });
    let (ok, report) = submit(
        &["--inspect"],
        &inspection.to_string(),
        &workspace.0.join("inspection.json"),
    );
    assert!(ok, "{report}");
    let faces = &report["geometry"]["faces"];
    assert_eq!(faces["total"], 1);
    let face = &faces["items"][0];
    assert!((face["center_mm"][2].as_f64().unwrap() - 17.0).abs() < 1e-7);
    assert!(face["normal"][0].as_f64().unwrap() < -0.09);

    let mut invalid_plane = request.clone();
    let operation =
        &mut invalid_plane["model"]["family"]["features"][1]["operation"]["replace_planar_face"];
    operation["origin"] = point(0.0, 0.0, -5.0);
    operation["normal"] = json!(VectorExpr::Literal(VectorQuantity::scalars(-0.5, 0.0, 1.0)));
    let invalid = workspace.0.join("invalid-plane");
    let (ok, report) = submit(&[], &invalid_plane.to_string(), &invalid);
    assert!(!ok, "{report}");
    assert!(
        report["message"]
            .as_str()
            .unwrap()
            .contains("trim only adjacent faces"),
        "{report}"
    );
    assert!(!invalid.exists());

    let edit = |feature| {
        json!({
            "schema": "occb-model-edit-v1",
            "model": model,
            "outputs": request["outputs"],
            "changes": [{"action": "replace_feature", "family": "bracket", "expected": source, "feature": feature}],
            "revision": {"id": "vendor-revision", "author": "test", "recorded_at": "2026-12-18", "message": "Update supplier STEP"},
            "step": false,
            "preview": false
        })
    };
    let matched = workspace.0.join("matched");
    let (ok, report) = submit(
        &["--edit"],
        &edit(supplier_step(&source_path, -2.0, 22.0)).to_string(),
        &matched,
    );
    assert!(ok, "{report}");
    assert!((report["outputs"][0]["volume_mm3"].as_f64().unwrap() - 22800.0).abs() < 1e-6);
    assert!(matched.join("changes.json").is_file());

    let rejected = workspace.0.join("new-supplier");
    let (ok, report) = submit(
        &["--edit"],
        &edit(supplier_step(&source_path, 0.0, 19.0)).to_string(),
        &rejected,
    );
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "regeneration");
    let message = report["message"].as_str().unwrap();
    assert!(
        message.contains("machined") && message.contains("replace planar face selector"),
        "{report}"
    );
    assert!(!rejected.exists());
    let mut preview = edit(supplier_step(&source_path, 0.0, 19.0));
    preview["reference_checks"] = json!([
        {"kind":"named", "instance":"bracket", "output":"source", "name":"mount"},
        {"kind":"named", "instance":"bracket", "output":"machined", "name":"mount"}
    ]);
    let (ok, report) = submit(
        &["--preview-edit"],
        &preview.to_string(),
        &workspace.0.join("blocked-preview"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["reference_checks"][0]["status"], "missing");
    assert_eq!(report["reference_checks"][1]["status"], "unavailable");
    assert!(
        report["reference_checks"][1]["message"]
            .as_str()
            .unwrap()
            .contains("machined")
    );
    assert_eq!(fs::read_to_string(saved_path).unwrap(), saved);
}

fn supplier_revision(path: &Path, split: bool, height: f64) -> Value {
    let session = Session::new().unwrap();
    let housing = session
        .create_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(40.0, 30.0, height))
        .unwrap();
    let cutter = if split {
        session.create_box(
            Vec3::new(18.0, -1.0, height - 2.0),
            Vec3::new(4.0, 32.0, 4.0),
        )
    } else {
        session.create_cylinder(
            Vec3::new(10.0, 15.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            2.0,
            height + 2.0,
        )
    }
    .unwrap();
    session
        .save_step(&session.cut(&housing, &cutter).unwrap(), path)
        .unwrap();
    json!({"id":"source","operation":{"step_solid":{"step":fs::read_to_string(path).unwrap()}}})
}

fn length(value: f64) -> Value {
    json!({"value": value, "dimension": "length", "unit": "millimeter"})
}

#[test]
fn guided_bore_repair_moves_fastener_and_checks_fit_in_both_configurations() {
    let workspace = Workspace::new();
    let session = Session::new().unwrap();
    let stock = session
        .create_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(40.0, 30.0, 20.0))
        .unwrap();
    let bore = |name: &str, x| {
        let cutter = session
            .create_cylinder(
                Vec3::new(x, 15.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
                2.0,
                22.0,
            )
            .unwrap();
        let path = workspace.0.join(name);
        session
            .save_step(&session.cut(&stock, &cutter).unwrap(), &path)
            .unwrap();
        json!({"id":"source","operation":{"step_solid":{"step":fs::read_to_string(path).unwrap()}}})
    };
    let old = bore("old.step", 10.0);
    let revised = bore("revised.step", 14.0);
    let axis = json!({"literal": VectorQuantity::scalars(0.0,0.0,1.0)});
    let scalar = |value| json!({"scalar": length(value)});
    let start = Placement::translated(VectorQuantity::lengths(
        10.0,
        15.0,
        -1.0,
        LengthUnit::Millimeter,
    ));
    let housing = json!({"instance":"housing","output":"source"});
    let fastener = json!({"instance":"fastener","output":"pin"});
    let outputs = json!([housing, fastener]);
    let top = |id| {
        json!({"id":id,"kind":{"face_plane":{"input":"source","distance":{"literal":length(0.0)},
            "face":{"at_extreme":{"axis":"z","extremum":"maximum","tolerance":{"literal":length(1e-6)}}}
        }}})
    };
    let model = json!({
        "schema_version":occt_parametric::CURRENT_SCHEMA_VERSION,
        "family":{"id":"housing","version":1,"parameters":[],"features":[old],"requirements":[],
            "datums":[{"id":"bore","kind":{"circular_edge_axis":{"input":"source","edge":{
                "nearest_center":{"target":point(10.0,15.0,20.0),"maximum_distance":{"literal":length(0.01)}}
            }}}},top("deck")]},
        "additional_families":[{"id":"fastener","version":1,"requirements":[],
            "parameters":[{"id":"radius","parameter_type":{"scalar":"length"},"default":scalar(1.75)}],
            "datums":[{"id":"shank","kind":{"axis":{"origin":point(0.0,0.0,0.0),"direction":axis}}},
                {"id":"head","kind":{"point":{"origin":point(0.0,0.0,22.0)}}}],
            "features":[{"id":"pin","operation":{"cylinder":{"origin":point(0.0,0.0,0.0),"axis":axis,
                "radius":{"parameter":"radius"},"height":{"literal":length(22.0)}}}}]}],
        "instances":[{"base":{"id":"housing","overrides":{},"provenance":"test"}},
            {"base":{"id":"fastener","family":"fastener","placement":start,"overrides":{},"provenance":"test"}}],
        "drawings":[{"id":"bom","title":"Bracket assembly","paper_size_mm":[210.0,297.0],
            "parts_list":{"position_mm":[25.0,180.0],"part_numbers":{"housing":"BR-A"}},
            "views":[{"id":"front","outputs":outputs,"origin":VectorQuantity::lengths(0.0,0.0,0.0,LengthUnit::Millimeter),
                "direction":VectorQuantity::scalars(0.0,0.0,1.0),"x_axis":VectorQuantity::scalars(1.0,0.0,0.0),
                "paper_origin_mm":[20.0,20.0],"scale":1.0,"show_hidden":false}]}],
        "assembly":{"configurations":[{"id":"production"},{"id":"service","overrides":{"fastener":{"radius":scalar(1.9)}},
            "relationships":{"concentric":{"id":"concentric","kind":"coincident","first":{"instance":"housing","datum":"bore"},
                "second":{"instance":"fastener","datum":"shank"}}}}],
            "relationships":[{"id":"concentric","kind":"coincident","first":{"instance":"housing","datum":"bore"},
                "second":{"instance":"fastener","datum":"shank"}}],
            "requirements":[{"id":"fastener-fit","version":1,"kind":"assembly","priority":"required","provenance":"test",
                "statement":"Fastener clears the bore wall","rule":{"minimum_clearance":{"first":{"explicit":[housing]},
                    "second":{"explicit":[fastener]},"minimum":length(0.05)}}},
                {"id":"head-height","version":1,"kind":"assembly","priority":"required","provenance":"test",
                    "statement":"The head clears the mounting face","rule":{"datum_clearance":{
                        "first":{"instance":"housing","datum":"deck"},"second":{"instance":"fastener","datum":"head"},
                        "minimum":length(0.5),"maximum":length(1.5)}}}]}
    });
    let built = workspace.0.join("assembled");
    let (ok, report) = submit(&[], &json!({"schema":"occb-model-request-v1","model":model,"outputs":outputs,"step":false,"preview":false}).to_string(), &built);
    assert!(ok, "{report}");
    let accepted = built.join("model.json");
    let original = fs::read(&accepted).unwrap();
    let mut request = json!({
        "schema":"occb-model-edit-v1","model":serde_json::from_slice::<Value>(&original).unwrap(),"outputs":outputs,
        "configuration":"production","configuration_checks":{"configurations":["production","service"]},
        "step":false,"preview":false,"changes":[{"action":"replace_feature","family":"housing","expected":old,"feature":revised}],
        "placement_solve":{"free":[{"instance":"fastener","expected":start}]},
        "revision":{"id":"bore-revision","author":"test","recorded_at":"2026-12-19","message":"Move supplier bore"}
    });
    let (ok, report) = submit(
        &["--preview-edit"],
        &request.to_string(),
        &workspace.0.join("broken"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["placement_solve"]["solved"], false);
    let repair = &report["relationship_checks"][0]["repair_options"][0];
    assert_eq!(repair["status"], "missing", "{report}");
    assert_eq!(repair["candidate_count"], 2);
    let candidate = &repair["candidates"][0];
    assert!((candidate["center_mm"][0].as_f64().unwrap() - 14.0).abs() < 1e-6);
    assert!((candidate["axis_direction"][2].as_f64().unwrap().abs() - 1.0).abs() < 1e-6);
    assert!((candidate["radius_mm"].as_f64().unwrap() - 2.0).abs() < 1e-6);
    let rejected = workspace.0.join("unrepaired");
    let (ok, report) = submit(&["--edit"], &request.to_string(), &rejected);
    assert!(!ok, "{report}");
    assert!(!rejected.exists());
    request["changes"]
        .as_array_mut()
        .unwrap()
        .push(candidate["change"].clone());
    request["reference_checks"] = json!([{"kind":"datum","instance":"housing","name":"bore"}]);
    let mut oversized = request.clone();
    let mut service = request["model"]["assembly"]["configurations"][1].clone();
    let expected = service.clone();
    service["overrides"]["fastener"]["radius"] = scalar(2.2);
    oversized["changes"].as_array_mut().unwrap().push(json!({
        "action":"replace_configuration","expected":expected,"configuration":service
    }));
    let rejected = workspace.0.join("oversized");
    let (ok, report) = submit(&["--edit"], &oversized.to_string(), &rejected);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "configurations");
    assert_eq!(report["placement_solve"]["solved"], true);
    assert_eq!(
        report["configuration_checks"][1]["required_failures"],
        json!(["assembly/fastener-fit"])
    );
    assert!(!rejected.exists());

    let (ok, report) = submit(
        &["--preview-edit"],
        &request.to_string(),
        &workspace.0.join("selected"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["configuration_checks_passed"], true);
    assert_eq!(report["reference_checks"][0]["geometry"]["kind"], "axis");
    let accepted_repair = workspace.0.join("repaired");
    let (ok, report) = submit(&["--edit"], &request.to_string(), &accepted_repair);
    assert!(ok, "{report}");
    let saved =
        ModelDocument::from_json(&fs::read_to_string(accepted_repair.join("model.json")).unwrap())
            .unwrap();
    for (configuration, gap) in [("production", 0.25), ("service", 0.10)] {
        let mut graph = saved.instance_graph().unwrap();
        graph.set_active_configuration(Some(configuration)).unwrap();
        let generation = graph.regenerate_all(&session).unwrap();
        let fit = generation
            .check_pair(
                &session,
                &serde_json::from_value(housing.clone()).unwrap(),
                &serde_json::from_value(fastener.clone()).unwrap(),
                CollisionOptions::default(),
            )
            .unwrap();
        assert!((fit.separation_mm - gap).abs() < 1e-6, "{fit:?}");
    }
    assert_eq!(fs::read(accepted).unwrap(), original);

    let model: Value = serde_json::from_slice(&original).unwrap();
    let old_component = model["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["base"]["id"] == "housing")
        .unwrap();
    let mut bracket = model["family"].clone();
    bracket["id"] = json!("BR-B");
    bracket["features"][0] = revised;
    bracket["datums"][0]["id"] = json!("mounting-axis");
    bracket["datums"][0]["kind"]["circular_edge_axis"]["edge"]["nearest_center"]["target"] =
        point(14.0, 15.0, 20.0);
    bracket["datums"][1] = top("mounting-face");
    let mut swap = json!({
        "schema":"occb-model-edit-v1","model":model,"outputs":outputs,"configuration":"production","step":false,"preview":false,
        "configuration_checks":{"configurations":["production"],"bom_drawing":"bom"},
        "configuration_placement_solves":[{"configuration":"production","free":[{"instance":"fastener","expected":start}]},
            {"configuration":"service","free":[{"instance":"fastener","expected":start}]}],
        "changes":[{"action":"add_family","definition":bracket},
            {"action":"replace_component","instance":"housing","expected":old_component,"family":"BR-B",
                "datum_map":{}}],
        "revision":{"id":"bracket-swap","author":"test","recorded_at":"2026-12-19","message":"Install the BR-B bracket"}
    });
    let blocked = workspace.0.join("unmapped-bracket");
    let (ok, report) = submit(&["--edit"], &swap.to_string(), &blocked);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "component");
    assert!(report["message"].as_str().unwrap().contains("concentric"));
    assert!(!blocked.exists());

    swap["changes"][1]["datum_map"]["bore"] = json!("mounting-axis");
    let (ok, report) = submit(
        &["--edit"],
        &swap.to_string(),
        &workspace.0.join("unmapped-clearance"),
    );
    assert!(!ok, "{report}");
    assert!(report["message"].as_str().unwrap().contains("deck"));
    swap["changes"][1]["datum_map"]["deck"] = json!("mounting-face");
    let (ok, report) = submit(
        &["--preview-edit"],
        &swap.to_string(),
        &workspace.0.join("preview-bracket"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["configuration_placement_solves_passed"], true);
    assert_eq!(report["configuration_checks_passed"], true);
    for row in report["configuration_checks"].as_array().unwrap() {
        assert_eq!(row["bom_changes"]["before"][0]["part"], "BR-A");
        assert_eq!(row["bom_changes"]["after"][0]["part"], "BR-B");
        assert_eq!(
            row["bom_changes"]["after"][0]["instances"],
            json!(["housing"])
        );
    }

    oversized["changes"] = json!([
        swap["changes"][0],
        swap["changes"][1],
        oversized["changes"][2]
    ]);
    oversized.as_object_mut().unwrap().remove("placement_solve");
    oversized
        .as_object_mut()
        .unwrap()
        .remove("reference_checks");
    oversized["configuration_placement_solves"] = swap["configuration_placement_solves"].clone();
    let blocked = workspace.0.join("oversized-bracket");
    let (ok, report) = submit(&["--edit"], &oversized.to_string(), &blocked);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "configurations");
    assert_eq!(
        report["configuration_checks"][1]["required_failures"],
        json!(["assembly/fastener-fit"])
    );
    assert!(!blocked.exists());

    let replacement = workspace.0.join("accepted-bracket");
    let (ok, report) = submit(&["--edit"], &swap.to_string(), &replacement);
    assert!(ok, "{report}");
    let saved =
        ModelDocument::from_json(&fs::read_to_string(replacement.join("model.json")).unwrap())
            .unwrap();
    assert_eq!(
        saved
            .instance_graph()
            .unwrap()
            .resolve("housing")
            .unwrap()
            .definition
            .id,
        "BR-B"
    );
    assert_eq!(saved.assembly.relationships[0].first.datum, "mounting-axis");
    assert_eq!(
        saved.assembly.configurations[1].relationships["concentric"]
            .as_ref()
            .unwrap()
            .first
            .datum,
        "mounting-axis"
    );
    assert_eq!(fs::read(built.join("model.json")).unwrap(), original);
}

#[test]
fn repaired_supplier_revision_rebuilds_both_configurations_with_clearance_and_bom() {
    let workspace = Workspace::new();
    let old = supplier_revision(&workspace.0.join("old.step"), false, 20.0);
    let revised = supplier_revision(&workspace.0.join("revised.step"), true, 20.0);
    let ruler = |axis, extremum| {
        json!({"at_extreme": {
            "axis": axis, "extremum": extremum, "tolerance": {"literal": length(1e-6)}
        }})
    };
    let mount = json!({"name":"mount", "target":{"faces":ruler("z", "maximum")}});
    let bore = json!({"name":"bore", "target":{"edges":{"circular_radius":{
        "minimum":{"literal":length(1.999)}, "maximum":{"literal":length(2.001)}
    }}}});
    let place = |id, family, z| {
        json!({"base":{
            "id":id, "family":family, "overrides":{},
            "placement":Placement::translated(VectorQuantity::lengths(0.0, 0.0, z, LengthUnit::Millimeter)),
            "provenance":"test"
        }})
    };
    let family = |id, output, height| {
        json!({
            "id":id, "version":1, "parameters":[], "requirements":[],
            "features":[{"id":output,"operation":{"box":{"origin":point(0.0,0.0,0.0),"size":point(40.0,30.0,height)}}}]
        })
    };
    let housing = json!({"instance":"housing", "output":"source"});
    let drawing = json!({
        "id":"assembly-bom","title":"Supplier assembly","paper_size_mm":[210.0,297.0],
        "parts_list":{"position_mm":[25.0,180.0]},
        "views":[{"id":"front","outputs":[housing,{"instance":"low","output":"cover"},
            {"instance":"high","output":"cover"},{"instance":"spacer","output":"spacer"}],
            "origin":VectorQuantity::lengths(0.0,0.0,0.0,LengthUnit::Millimeter),
            "direction":VectorQuantity::scalars(0.0,0.0,1.0),
            "x_axis":VectorQuantity::scalars(1.0,0.0,0.0),"paper_origin_mm":[20.0,20.0],
            "scale":1.0,"show_hidden":false}]
    });
    let outputs = |cover: &str, spacer: bool| {
        let mut result = vec![housing.clone(), json!({"instance":cover,"output":"cover"})];
        if spacer {
            result.push(json!({"instance":"spacer","output":"spacer"}));
        }
        result
    };
    let mut model = json!({
        "schema_version":occt_parametric::CURRENT_SCHEMA_VERSION,
        "family":{
            "id":"housing","version":1,"parameters":[],"requirements":[],"features":[old],
            "references":[mount, bore, {"name":"side","target":{"faces":ruler("x","minimum")}}],
            "datums":[{"id":"mount-plane","kind":{"face_plane":{
                "input":"source","face":{"named":"mount"},"distance":{"literal":length(0.0)}
            }}}]
        },
        "additional_families":[family("cover","cover",2.0),family("spacer","spacer",1.0)],
        "drawings":[drawing],
        "instances":[place("housing",None::<&str>,0.0), place("low",Some("cover"),25.0),
                     place("high",Some("cover"),29.0), place("spacer",Some("spacer"),23.0)],
        "assembly":{
            "configurations":[{"id":"compact","suppressed":["high","spacer"]},{"id":"tall","suppressed":["low"]}],
            "requirements":[{
                "id":"cover-clearance","version":1,"kind":"assembly","priority":"required",
                "statement":"cover clears the supplier housing","provenance":"test",
                "rule":{"minimum_clearance":{"first":{"explicit":[housing]},
                    "second":{"all_with_output":"cover"},"minimum":length(4.0)}}
            }]
        }
    });
    let initial = workspace.0.join("initial");
    let build = |model: &Value, selected: Vec<Value>, configuration: &str| {
        json!({
            "schema":"occb-model-request-v1","model":model,"outputs":selected,
            "configuration":configuration,"step":false,"preview":false
        })
    };
    let (ok, report) = submit(
        &[],
        &build(&model, outputs("low", false), "compact").to_string(),
        &initial,
    );
    assert!(ok, "{report}");
    let accepted = initial.join("model.json");
    let accepted_bytes = fs::read(&accepted).unwrap();
    model = serde_json::from_slice(&accepted_bytes).unwrap();

    let check = |name, count| {
        json!({
            "kind":"named","instance":"housing","output":"source","name":name,"expected_count":count
        })
    };
    let mut update = json!({
        "schema":"occb-model-edit-v1","model":model,"outputs":outputs("low", false),"step":false,"preview":false,
        "configuration":"compact",
        "changes":[{"action":"replace_feature","family":"housing","expected":old,"feature":revised}],
        "reference_checks":[check("side",1),check("mount",1),check("bore",2),
            {"kind":"datum","instance":"housing","name":"mount-plane"}],
        "revision":{"id":"supplier-change","author":"test","recorded_at":"2026-12-18","message":"Supplier revised housing"}
    });
    let preview = workspace.0.join("preview");
    let (ok, report) = submit(&["--preview-edit"], &update.to_string(), &preview);
    assert!(ok, "{report}");
    assert_eq!(report["reference_checks_passed"], false);
    let statuses: Vec<_> = report["reference_checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["status"].as_str().unwrap())
        .collect();
    assert_eq!(statuses, ["resolved", "ambiguous", "missing", "ambiguous"]);
    let rejected = workspace.0.join("rejected");
    let (ok, report) = submit(&["--edit"], &update.to_string(), &rejected);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "references");
    assert_eq!(report["reference_checks_passed"], false);
    assert!(!rejected.exists());
    assert_eq!(fs::read(&accepted).unwrap(), accepted_bytes);

    update["changes"].as_array_mut().unwrap().extend([
        json!({"action":"replace_reference","family":"housing","expected":mount,
        "reference":{"name":"mount","target":{"faces":{"nearest_center":{
            "target":point(9.0,15.0,20.0),"maximum_distance":{"literal":length(0.01)}
        }}}}}),
        json!({"action":"remove_reference","family":"housing","expected":bore}),
    ]);
    update["reference_checks"].as_array_mut().unwrap().remove(2);
    update["configuration_checks"] = json!({
        "configurations":["compact","tall"],"bom_drawing":"assembly-bom"
    });

    // The taller revision fits the active tall configuration but violates a
    // clearance in compact. Checking both must block the otherwise valid edit.
    let mut exceeds_clearance = update.clone();
    exceeds_clearance["configuration"] = json!("tall");
    exceeds_clearance["outputs"] = json!(outputs("high", true));
    exceeds_clearance["changes"][0]["feature"] =
        supplier_revision(&workspace.0.join("taller.step"), true, 23.0);
    exceeds_clearance["changes"][1]["reference"]["target"]["faces"]["nearest_center"]["target"] =
        point(9.0, 15.0, 23.0);
    let (ok, report) = submit(
        &["--preview-edit"],
        &exceeds_clearance.to_string(),
        &workspace.0.join("blocked-config-preview"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["configuration"], "tall");
    assert_eq!(report["reference_checks_passed"], true);
    assert_eq!(report["configuration_checks_passed"], false);
    assert_eq!(
        report["configuration_checks"][0]["configuration"],
        "compact"
    );
    assert_eq!(
        report["configuration_checks"][0]["reference_checks_passed"],
        true
    );
    assert_eq!(
        report["configuration_checks"][0]["required_failures"],
        json!(["assembly/cover-clearance"])
    );
    let measured = report["configuration_checks"][0]["verification"][0]["measured"]["value"]
        .as_f64()
        .unwrap();
    assert!((measured - 2.0).abs() < 1e-6, "{report}");
    assert_eq!(report["configuration_checks"][1]["configuration"], "tall");
    assert_eq!(report["configuration_checks"][1]["status"], "passed");
    let blocked = workspace.0.join("blocked-config-edit");
    let (ok, report) = submit(&["--edit"], &exceeds_clearance.to_string(), &blocked);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "configurations");
    assert_eq!(report["configuration_checks_passed"], false);
    assert!(!blocked.exists());
    assert_eq!(fs::read(&accepted).unwrap(), accepted_bytes);

    let mut wrong_spacer = update.clone();
    wrong_spacer["changes"].as_array_mut().unwrap().push(json!({
        "action":"add_requirement","family":"spacer","requirement":{
            "id":"spacer-volume","version":1,"kind":"validation","priority":"required",
            "statement":"spacer has at least 1300 cubic millimeters of material","provenance":"test",
            "rule":{"volume_range":{"output":"spacer","minimum":{"value":1300,"unit":"millimeter"},
                "maximum":{"value":1400,"unit":"millimeter"}}},"traces":[{"feature":"spacer"}]
        }
    }));
    let rejected_spacer = workspace.0.join("rejected-spacer");
    let (ok, report) = submit(&["--edit"], &wrong_spacer.to_string(), &rejected_spacer);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "configurations");
    assert_eq!(report["configuration_checks"][0]["status"], "passed");
    assert_eq!(
        report["configuration_checks"][1]["required_failures"],
        json!(["spacer/spacer-volume"])
    );
    assert!(!rejected_spacer.exists());

    let repaired = workspace.0.join("repaired");
    let (ok, report) = submit(&["--edit"], &update.to_string(), &repaired);
    assert!(ok, "{report}");
    assert_eq!(report["reference_checks_passed"], true);
    assert_eq!(report["configuration_checks_passed"], true);
    assert_eq!(report["configuration"], "compact");
    for (index, count) in [2, 3].into_iter().enumerate() {
        let row = &report["configuration_checks"][index];
        assert_eq!(row["status"], "passed");
        assert_eq!(row["bom"]["item_count"], count);
        assert_eq!(row["verification"][0]["requirement"], "cover-clearance");
        assert_eq!(row["verification"][0]["status"], "passed");
    }
    assert_eq!(
        report["configuration_checks"][1]["bom"]["items"][2]["family"],
        "spacer"
    );
    let origin = &report["reference_checks"][2]["geometry"]["origin_mm"];
    assert!((origin[0].as_f64().unwrap() - 9.0).abs() < 1e-6, "{report}");

    let saved = ModelDocument::from_json(&fs::read_to_string(repaired.join("model.json")).unwrap())
        .unwrap();
    assert_eq!(saved.assembly.active_configuration, None);
    let drawing: DrawingDefinition = saved.drawings[0].clone();
    let session = Session::new().unwrap();
    for (configuration, cover, has_spacer, gap) in
        [("compact", "low", false, 5.0), ("tall", "high", true, 9.0)]
    {
        let saved_json = serde_json::to_value(&saved).unwrap();
        let (ok, report) = submit(
            &[],
            &build(&saved_json, outputs(cover, has_spacer), configuration).to_string(),
            &workspace.0.join(configuration),
        );
        assert!(ok, "{report}");
        assert_eq!(report["configuration"], configuration);
        assert!(
            report["verification"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["requirement"] == "cover-clearance" && row["status"] == "passed"),
            "{report}"
        );
        let mut graph = saved.instance_graph().unwrap();
        graph.set_active_configuration(Some(configuration)).unwrap();
        let generation = graph.regenerate_all(&session).unwrap();
        let clearance = generation
            .check_pair(
                &session,
                &InstanceOutputRef {
                    instance: "housing".into(),
                    output: "source".into(),
                },
                &InstanceOutputRef {
                    instance: cover.into(),
                    output: "cover".into(),
                },
                CollisionOptions::default(),
            )
            .unwrap();
        assert!((clearance.separation_mm - gap).abs() < 1e-6);
        let bom = drawing.parts_list_items(&graph).unwrap();
        let expected = if has_spacer {
            vec!["housing", "cover", "spacer"]
        } else {
            vec!["housing", "cover"]
        };
        assert_eq!(
            bom.iter()
                .map(|entry| entry.family.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(bom.iter().all(|entry| entry.quantity == 1));
    }

    let plane = |id, z| {
        json!({"id":id,"kind":{"plane":{
            "origin":point(0.0,0.0,z), "normal":{"literal":VectorQuantity::scalars(0.0,0.0,1.0)}
        }}})
    };
    let mate = |id, distance| {
        json!({"id":id,"kind":{"distance":length(distance)},
            "first":{"instance":"housing","datum":"seat"},
            "second":{"instance":"low","datum":"underside"}})
    };
    let placement =
        |z| Placement::translated(VectorQuantity::lengths(0.0, 0.0, z, LengthUnit::Millimeter));
    let seat_face = json!({"name":"seat-face","target":{"faces":{"intersection":[
        ruler("z","maximum"),
        {"normal_aligned":{"direction":{"literal":VectorQuantity::scalars(0.0,0.0,1.0)},
            "minimum_dot":{"literal":{"value":0.999,"dimension":"scalar","unit":null}}}}
    ]}}});
    let mut seat_cover = json!({
        "schema":"occb-model-edit-v1","model":saved,"configuration":"compact",
        "outputs":outputs("low",false),"step":false,"preview":false,
        "revision":{"id":"seat-cover","author":"test","recorded_at":"2026-12-18","message":"Mate cover to housing"},
        "changes":[
            {"action":"add_datum","family":"housing","datum":{"id":"seat","kind":{"face_plane":{
                "input":"source","face":{"named":"seat-face"},"distance":{"literal":length(0.0)}
            }}}},
            {"action":"add_datum","family":"cover","datum":plane("underside",0.0)},
            {"action":"replace_placement","instance":"low","expected":placement(25.0),"placement":placement(28.0)},
            {"action":"add_relationship","relationship":mate("cover-gap",6.0)},
            {"action":"add_reference","family":"housing","reference":seat_face},
            {"action":"replace_feature","family":"housing","expected":revised,"feature":old}
        ],
        "placement_solve":{"free":[{"instance":"low","expected":placement(25.0)}]},
        "reference_checks":[{"kind":"datum","instance":"housing","name":"seat"}],
        "configuration_checks":{"configurations":["compact","tall"]}
    });
    let source_model = repaired.join("model.json");
    let source_bytes = fs::read(&source_model).unwrap();
    let preview = workspace.0.join("seat-preview");
    let (ok, report) = submit(&["--preview-edit"], &seat_cover.to_string(), &preview);
    assert!(ok, "{report}");
    assert_eq!(report["placement_solve"]["solved"], true);
    assert_eq!(report["placement_solve"]["free_degrees"], 3);
    assert_eq!(report["relationship_checks_passed"], true);
    assert_eq!(report["configuration_checks_passed"], true);
    assert_eq!(
        report["configuration_checks"][1]["relationship_checks"][0]["status"],
        "suppressed"
    );

    let mut conflicting = seat_cover.clone();
    conflicting["changes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"action":"add_relationship","relationship":mate("conflict",2.0)}));
    let rejected = workspace.0.join("rejected-mates");
    let (ok, report) = submit(&["--edit"], &conflicting.to_string(), &rejected);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "placement_solve");
    assert_eq!(report["placement_solve"]["solved"], false);
    assert!(!rejected.exists());

    let mut too_close = seat_cover.clone();
    too_close["changes"][3]["relationship"] = mate("cover-gap", 2.0);
    let rejected = workspace.0.join("rejected-clearance");
    let (ok, report) = submit(&["--edit"], &too_close.to_string(), &rejected);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "configurations");
    assert_eq!(report["placement_solve"]["solved"], true);
    assert_eq!(
        report["configuration_checks"][0]["required_failures"],
        json!(["assembly/cover-clearance"])
    );
    assert!(!rejected.exists());
    assert_eq!(fs::read(&source_model).unwrap(), source_bytes);

    let accepted_mate = workspace.0.join("seated");
    let (ok, report) = submit(&["--edit"], &seat_cover.to_string(), &accepted_mate);
    assert!(ok, "{report}");
    let minimum_z = report["outputs"][1]["bounds_mm"]["min"][2]
        .as_f64()
        .unwrap();
    assert!((minimum_z - 26.0).abs() < 1e-6, "{report}");
    let saved_mate =
        ModelDocument::from_json(&fs::read_to_string(accepted_mate.join("model.json")).unwrap())
            .unwrap();
    let graph = saved_mate.instance_graph().unwrap();
    assert_eq!(graph.node("housing").unwrap().placement(), placement(0.0));
    assert_eq!(graph.node("high").unwrap().placement(), placement(29.0));
    assert!(
        AssemblyDatums::new(&session)
            .check(&graph, &graph.assembly.relationships[0])
            .unwrap()
            .satisfied
    );

    seat_cover["placement_solve"]["free"][0]["expected"] = json!(placement(24.0));
    let (ok, report) = submit(
        &["--edit"],
        &seat_cover.to_string(),
        &workspace.0.join("stale-mate"),
    );
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "conflict");

    let mut follow_face = seat_cover;
    follow_face["model"] = json!(saved_mate);
    follow_face["placement_solve"]["free"][0]["expected"] =
        json!(graph.node("low").unwrap().placement());
    follow_face["revision"]["id"] = json!("follow-face");
    let taller = supplier_revision(&workspace.0.join("raised-seat.step"), false, 23.0);
    follow_face["changes"] =
        json!([{"action":"replace_feature","family":"housing","expected":old,"feature":taller}]);

    // The recorded mate already protects this face, even if the caller omits
    // a separate face check or the list of instances that are free to move.
    follow_face
        .as_object_mut()
        .unwrap()
        .remove("reference_checks");
    let mut fixed = follow_face.clone();
    fixed.as_object_mut().unwrap().remove("placement_solve");
    let blocked = workspace.0.join("blocked-fixed-cover");
    let (ok, report) = submit(&["--edit"], &fixed.to_string(), &blocked);
    assert!(!ok, "{report}");
    assert_eq!(report["stage"], "relationships");
    assert!(!blocked.exists());

    let (ok, report) = submit(
        &["--preview-edit"],
        &follow_face.to_string(),
        &workspace.0.join("preview-follow-face"),
    );
    assert!(ok, "{report}");
    assert_eq!(report["configuration_checks_passed"], true);
    let solved_z =
        report["placement_solve"]["placements"][0]["placement"]["translation"]["z"]["value"]
            .as_f64()
            .unwrap();
    assert!((solved_z - 29.0).abs() < 1e-6, "{report}");

    let followed = workspace.0.join("followed-face");
    let (ok, report) = submit(&["--edit"], &follow_face.to_string(), &followed);
    assert!(ok, "{report}");
    assert_eq!(report["configuration_checks_passed"], true);
    let minimum_z = report["outputs"][1]["bounds_mm"]["min"][2]
        .as_f64()
        .unwrap();
    assert!((minimum_z - 29.0).abs() < 1e-6, "{report}");

    let mut guarded: Value =
        serde_json::from_slice(&fs::read(followed.join("model.json")).unwrap()).unwrap();
    guarded["assembly"]["requirements"].as_array_mut().unwrap().push(json!({
        "id":"seat-verified","version":1,"kind":"assembly","priority":"required","statement":"cover is mated to the supplier housing",
        "provenance":"test","rule":{"relationship_satisfied":{"relationship":"cover-gap"}}
    }));
    let (ok, report) = submit(
        &[],
        &build(&guarded, outputs("low", false), "compact").to_string(),
        &workspace.0.join("verify-face-mate"),
    );
    assert!(ok, "{report}");
    assert!(
        report["verification"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["requirement"] == "seat-verified" && row["status"] == "passed")
    );

    let tilted_box = session
        .create_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(40.0, 30.0, 20.0))
        .unwrap();
    let tilted_box = session
        .rotate(
            &tilted_box,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            0.1,
        )
        .unwrap();
    let missing_path = workspace.0.join("tilted-seat.step");
    session.save_step(&tilted_box, &missing_path).unwrap();
    let missing = json!({"id":"source","operation":{"step_solid":{"step":fs::read_to_string(missing_path).unwrap()}}});
    let seated_bytes = fs::read(accepted_mate.join("model.json")).unwrap();
    for (feature, status) in [(revised, "ambiguous"), (missing, "missing")] {
        follow_face["changes"][0]["feature"] = feature;
        let (ok, report) = submit(
            &["--preview-edit"],
            &follow_face.to_string(),
            &workspace.0.join(format!("seat-preview-{status}")),
        );
        assert!(ok, "{report}");
        assert_eq!(report["placement_solve"]["solved"], false);
        assert_eq!(
            report["placement_solve"]["error"]["status"], status,
            "{report}"
        );
        assert_eq!(report["relationship_checks"][0]["status"], status);
        let repair = &report["relationship_checks"][0]["repair_options"][0];
        assert_eq!(repair["instance"], "housing");
        assert_eq!(repair["datum"], "seat");
        assert_eq!(repair["output"], "source");
        assert_eq!(repair["status"], status);
        let candidates = repair["candidates"].as_array().unwrap();
        assert!(!candidates.is_empty(), "{repair}");
        assert!(
            candidates
                .iter()
                .all(|face| face["area_mm2"].as_f64().is_some_and(|area| area > 0.0))
        );
        let blocked = workspace.0.join(format!("seat-blocked-{status}"));
        let (ok, report) = submit(&["--edit"], &follow_face.to_string(), &blocked);
        assert!(!ok, "{report}");
        assert_eq!(report["stage"], "placement_solve");
        assert!(!blocked.exists());

        if status == "ambiguous" {
            assert_eq!(repair["source"], "selector_matches");
            assert_eq!(candidates.len(), 2);
            for (index, face) in candidates.iter().enumerate() {
                assert!((face["center_mm"][2].as_f64().unwrap() - 20.0).abs() < 1e-6);
                assert!((face["normal"][2].as_f64().unwrap() - 1.0).abs() < 1e-6);
                let change = &face["change"];
                assert_eq!(change["action"], "replace_datum");
                assert_eq!(
                    change["expected"]["kind"]["face_plane"]["face"],
                    json!({"named":"seat-face"})
                );
                let mut selected = follow_face.clone();
                selected["changes"]
                    .as_array_mut()
                    .unwrap()
                    .push(change.clone());
                let (ok, result) = submit(
                    &["--preview-edit"],
                    &selected.to_string(),
                    &workspace.0.join(format!("preview-repair-{index}")),
                );
                assert!(ok, "{result}");
                assert_eq!(result["placement_solve"]["solved"], true);
                assert_eq!(result["configuration_checks_passed"], true);
                if index == 1 {
                    let (ok, result) = submit(
                        &["--edit"],
                        &selected.to_string(),
                        &workspace.0.join("accepted-repair"),
                    );
                    assert!(ok, "{result}");
                    let z = result["outputs"][1]["bounds_mm"]["min"][2]
                        .as_f64()
                        .unwrap();
                    assert!((z - 26.0).abs() < 1e-6);
                }
            }
        } else {
            assert_eq!(repair["source"], "step_output");
            assert_eq!(repair["candidate_count"], 6);
            assert!(candidates[0]["normal"][2].as_f64().unwrap() > 0.99);
        }
    }
    assert_eq!(
        fs::read(accepted_mate.join("model.json")).unwrap(),
        seated_bytes
    );
}
