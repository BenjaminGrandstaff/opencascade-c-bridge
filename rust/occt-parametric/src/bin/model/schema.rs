//! Authoring schemas generated from the engine's serde-compatible Rust types.
use super::*;

pub const DOCUMENT_NAMES: &[&str] = &[
    "request",
    "model",
    "feature",
    "parameter",
    "sketch",
    "requirement",
    "inspection",
    "face_selector",
    "edge_selector",
    "edit",
    "change",
    "sketch_change",
    "view",
    "dxf_import",
    "step_import",
];

pub fn capabilities() -> Value {
    json!({
        "schema": "occb-model-capabilities-v1",
        "cli_version": env!("CARGO_PKG_VERSION"),
        "model_schema_version": CURRENT_SCHEMA_VERSION,
        "stdin_argument": "-",
        "report_stream": "stderr",
        "schema_names": DOCUMENT_NAMES,
        "operations": {
            "build": {"args": [], "request_schema": "request", "destination": "directory"},
            "inspect": {"args": ["--inspect"], "request_schema": "inspection", "destination": "file"},
            "edit": {"args": ["--edit"], "request_schema": "edit", "destination": "directory"},
            "preview_edit": {"args": ["--preview-edit"], "request_schema": "edit", "destination": "directory"},
            "visualize": {"args": ["--visualize"], "request_schema": "view", "destination": "directory"},
            "import_dxf": {"args": ["--import-dxf"], "request_schema": "dxf_import", "destination": "file"},
            "import_step": {"args": ["--import-step"], "request_schema": "step_import", "destination": "file"}
        }
    })
}

pub fn document(name: &str) -> Option<Value> {
    let mut schema = match name {
        "request" => serde_json::to_value(schemars::schema_for!(Request)),
        "model" => serde_json::to_value(schemars::schema_for!(ModelDocument)),
        "feature" => serde_json::to_value(schemars::schema_for!(FeatureOperation)),
        "parameter" => serde_json::to_value(schemars::schema_for!(ParameterDefinition)),
        "sketch" => serde_json::to_value(schemars::schema_for!(SketchDefinition)),
        "requirement" => serde_json::to_value(schemars::schema_for!(Requirement)),
        "inspection" => serde_json::to_value(schemars::schema_for!(inspect::Inspection)),
        "face_selector" => serde_json::to_value(schemars::schema_for!(FaceSelector)),
        "edge_selector" => serde_json::to_value(schemars::schema_for!(EdgeSelector)),
        "edit" => serde_json::to_value(schemars::schema_for!(patch::PatchRequest)),
        "sketch_change" => serde_json::to_value(schemars::schema_for!(patch::sketch::SketchChange)),
        "change" => serde_json::to_value(schemars::schema_for!(patch::Change)),
        "view" => serde_json::to_value(schemars::schema_for!(visualize::ViewRequest)),
        "dxf_import" => serde_json::to_value(schemars::schema_for!(dxf_import::Request)),
        "step_import" => serde_json::to_value(schemars::schema_for!(step_import::Request)),
        _ => return None,
    }
    .expect("JSON Schema is serializable");
    if name == "request" {
        schema["properties"]["schema"] = json!({"type":"string","const":"occb-model-request-v1"});
        schema["properties"]["outputs"]["minItems"] = json!(1);
        schema["properties"]["outputs"]["maxItems"] = json!(10_000);
        schema["properties"]["edits"]["maxItems"] = json!(10_000);
        schema["$defs"]["ModelDocument"]["properties"]["schema_version"] =
            json!({"type":"integer","const":CURRENT_SCHEMA_VERSION});
    } else if name == "view" {
        schema["properties"]["schema"] = json!({"type":"string","const":"occb-model-view-v1"});
        schema["$defs"]["ModelDocument"]["properties"]["schema_version"] =
            json!({"type":"integer","const":CURRENT_SCHEMA_VERSION});
    } else if name == "edit" {
        schema["properties"]["schema"] = json!({"type":"string","const":"occb-model-edit-v1"});
        schema["properties"]["changes"]["maxItems"] = json!(10000);
        schema["properties"]["edits"]["maxItems"] = json!(10000);
        schema["properties"]["outputs"]["minItems"] = json!(1);
        schema["properties"]["outputs"]["maxItems"] = json!(10000);
        schema["$defs"]["ModelDocument"]["properties"]["schema_version"] =
            json!({"type":"integer","const":CURRENT_SCHEMA_VERSION});
    } else if name == "inspection" {
        schema["properties"]["schema"] =
            json!({"type":"string","const":"occb-model-inspection-v1"});
        schema["properties"]["limit"]["minimum"] = json!(1);
        schema["properties"]["limit"]["maximum"] = json!(1000);
        schema["$defs"]["ModelDocument"]["properties"]["schema_version"] =
            json!({"type":"integer","const":CURRENT_SCHEMA_VERSION});
    } else if name == "model" {
        schema["properties"]["schema_version"] =
            json!({"type":"integer","const":CURRENT_SCHEMA_VERSION});
    } else if name == "dxf_import" {
        schema["properties"]["schema"] =
            json!({"type":"string","const":dxf_import::REQUEST_SCHEMA});
        schema["properties"]["feature_id"]["minLength"] = json!(1);
    } else if name == "step_import" {
        schema["properties"]["schema"] =
            json!({"type":"string","const":step_import::REQUEST_SCHEMA});
    }
    Some(schema)
}
