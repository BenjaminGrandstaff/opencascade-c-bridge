use occt_bridge::{Session, Vec3};
use occt_parametric::{VectorExpr, VectorQuantity};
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
    assert_eq!(fs::read_to_string(saved_path).unwrap(), saved);
}
