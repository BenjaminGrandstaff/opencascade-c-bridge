//! Imports one STEP solid into a standalone parametric model document.
use super::*;
use std::{collections::HashMap, fs::OpenOptions, io::Write};

pub(super) const REQUEST_SCHEMA: &str = "occb-step-import-v1";
const OUTPUT: &str = "source";

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    schema: String,
    /// Identifier for both the new part family and its base instance.
    #[schemars(length(min = 1))]
    part_id: String,
    /// Embedded STEP file text, up to 32 MiB.
    #[schemars(length(min = 1, max = MAX_EMBEDDED_STEP_BYTES))]
    step: String,
}

pub(super) fn run(path: &OsString, destination: &OsString) -> Result<Value, Failure> {
    let Request {
        schema,
        part_id,
        step,
    } = read_limited_request(
        path,
        2 * MAX_EMBEDDED_STEP_BYTES,
        "STEP import request is too large",
    )?;
    if schema != REQUEST_SCHEMA {
        return Err(failure("request", format!("expected {REQUEST_SCHEMA}")));
    }
    if part_id.trim().is_empty() {
        return Err(failure("request", "part_id must not be empty"));
    }
    let family = FamilyDefinition {
        id: part_id.clone(),
        version: 1,
        parameters: vec![],
        derived_parameters: vec![],
        derived_vector_parameters: vec![],
        constraints: vec![],
        features: vec![FeatureDefinition {
            id: OUTPUT.into(),
            operation: FeatureOperation::StepSolid(StepSolidOperation { step }),
        }],
        requirements: vec![],
        datums: vec![],
        references: vec![],
        feature_colors: Default::default(),
        assumptions: vec![],
        history: Default::default(),
    };
    let mut graph = InstanceGraph::new(&family);
    graph
        .add_base(&part_id, HashMap::new(), "STEP import")
        .map_err(|error| model_failure("validation", error))?;

    let session = Session::new().map_err(|error| failure("kernel", error))?;
    let part = graph
        .resolve(&part_id)
        .map_err(|error| model_failure("validation", error))?;
    let generation = part
        .regenerate(&session)
        .map_err(|error| model_failure("import", error))?;
    let solid = generation
        .shape(OUTPUT)
        .ok_or_else(|| failure("import", "STEP import produced no solid"))?;
    let bounds = session
        .exact_bounds(solid)
        .map_err(|error| failure("import", error))?;
    let volume = session
        .volume(solid)
        .map_err(|error| failure("import", error))?;

    let contents = ModelDocument::from_graph(&graph)
        .to_json_pretty()
        .map_err(|error| model_failure("validation", error))?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|error| failure("publication", error))?;
    if let Err(error) = file
        .write_all(contents.as_bytes())
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(destination);
        return Err(failure("publication", error));
    }

    Ok(json!({
        "schema": "occb-step-import-report-v1",
        "status": "imported",
        "model_schema_version": CURRENT_SCHEMA_VERSION,
        "instance": part_id,
        "output": OUTPUT,
        "volume_mm3": volume,
        "bounds_mm": {
            "min": [bounds.min.x, bounds.min.y, bounds.min.z],
            "max": [bounds.max.x, bounds.max.y, bounds.max.z],
        },
    }))
}
