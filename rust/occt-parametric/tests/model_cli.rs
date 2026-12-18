use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("occt-model-stdin-{}", std::process::id()));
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
    assert_eq!(operations.len(), 6);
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
