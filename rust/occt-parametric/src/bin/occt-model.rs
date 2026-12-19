//! One-shot, machine-readable model build, parameter edit, and export workflow.
#[path = "model/dxf_import.rs"]
mod dxf_import;
#[path = "model/inspect.rs"]
mod inspect;
#[path = "model/patch.rs"]
mod patch;
#[path = "model/preview.rs"]
mod preview;
#[path = "model/render.rs"]
mod render;
#[path = "model/report.rs"]
mod report;
#[path = "model/schema.rs"]
mod schema;
#[path = "model/step_import.rs"]
mod step_import;
#[path = "model/view_data/mod.rs"]
mod view_data;
#[path = "model/view_svg.rs"]
mod view_svg;
#[path = "model/visualize.rs"]
mod visualize;
use occt_bridge::{Session, StlOptions};
use occt_parametric::*;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    error::Error,
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Request {
    schema: String,
    model: ModelDocument,
    outputs: Vec<InstanceOutputRef>,
    /// Evaluate and export this named assembly configuration for the request.
    configuration: Option<String>,
    #[serde(default)]
    edits: Vec<Edit>,
    #[serde(default = "yes")]
    step: bool,
    /// Drawing whose GD&T the STEP file carries as semantic AP242 PMI on the
    /// faces its attachments name (schema 144); the report's `pmi` lists
    /// what was written, what read back and what was skipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    step_pmi: Option<String>,
    #[serde(default)]
    stl: bool,
    #[serde(default = "yes")]
    preview: bool,
    /// Shaded PNG renders of each selected output from standard views and
    /// through section planes, for visual review by multimodal clients. Each
    /// output's `renders` lists the images. Off unless given; `{}` renders
    /// the iso, front, top and right views at 512 px.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    renders: Option<render::RenderOptions>,
    /// A DXF cutting profile of each selected output, `NNNN.dxf`: a planar
    /// face with its outer boundary on layer OUTLINE, holes on HOLES and a
    /// flat pattern's bend lines on BEND, in millimeters, with exact lines,
    /// arcs, circles, ellipses and splines. `{}` exports the output's largest
    /// planar face; `face` selects one. Each output's `dxf` reports the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dxf: Option<DxfOptions>,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct DxfOptions {
    /// The face to export; default the largest planar face.
    #[serde(default)]
    face: Option<FaceSelector>,
    /// Add a sheet-metal flat pattern's bend lines on layer BEND; default true.
    #[serde(default = "yes")]
    bend_lines: bool,
}
fn yes() -> bool {
    true
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Edit {
    instance: String,
    parameter: String,
    value: ParameterValue,
}

#[derive(Debug)]
struct Failure {
    stage: &'static str,
    message: String,
    diagnostics: Value,
    /// Extra report fields, such as the verification table of a build that
    /// failed its required requirements; `Null` when there are none.
    details: Value,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.stage, self.message)
    }
}
impl Error for Failure {}
fn failure(stage: &'static str, error: impl std::fmt::Display) -> Failure {
    Failure {
        stage,
        message: error.to_string(),
        diagnostics: json!([]),
        details: Value::Null,
    }
}
fn model_failure(stage: &'static str, error: ModelError) -> Failure {
    Failure {
        stage,
        message: error.message,
        diagnostics: report::diagnostics(&error.diagnostics),
        details: Value::Null,
    }
}
fn open_request(source: &OsStr) -> Result<Box<dyn Read>, Failure> {
    if source == "-" {
        return Ok(Box::new(io::stdin().lock()));
    }
    let file = fs::File::open(source).map_err(|e| failure("request", e))?;
    Ok(Box::new(file))
}

fn read_request<T: DeserializeOwned>(source: &OsStr) -> Result<T, Failure> {
    let mut json = String::new();
    open_request(source)?
        .read_to_string(&mut json)
        .map_err(|e| failure("request", e))?;
    serde_json::from_str(&json).map_err(|e| failure("request", e))
}

fn read_limited_request<T: DeserializeOwned>(
    source: &OsStr,
    limit: usize,
    too_large: &'static str,
) -> Result<T, Failure> {
    if source != "-"
        && fs::metadata(source)
            .map_err(|e| failure("request", e))?
            .len()
            > limit as u64
    {
        return Err(failure("request", too_large));
    }
    let mut json = Vec::new();
    open_request(source)?
        .take(limit as u64 + 1)
        .read_to_end(&mut json)
        .map_err(|e| failure("request", e))?;
    if json.len() > limit {
        return Err(failure("request", too_large));
    }
    serde_json::from_slice(&json).map_err(|e| failure("request", e))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [flag] = args.as_slice()
        && flag == "--capabilities"
    {
        println!("{}", schema::capabilities());
        return ExitCode::SUCCESS;
    }
    if let [flag, name] = args.as_slice()
        && flag == "--schema"
    {
        return match name.to_str().and_then(schema::document) {
            Some(document) => {
                println!("{document}");
                ExitCode::SUCCESS
            }
            None => {
                eprintln!(
                    "unknown schema; choose {}",
                    schema::DOCUMENT_NAMES.join(", ")
                );
                ExitCode::FAILURE
            }
        };
    }
    let outcome = match args.as_slice() {
        [flag, request, destination] if flag == "--inspect" => inspect::run(request, destination),
        [flag, request, destination] if flag == "--import-dxf" => {
            dxf_import::run(request, destination)
        }
        [flag, request, destination] if flag == "--import-step" => {
            step_import::run(request, destination)
        }
        [flag, request, destination] if flag == "--preview-edit" => {
            patch::preview(request, destination)
        }
        [flag, request, destination] if flag == "--edit" => patch::run(request, destination),
        [flag, request, destination] if flag == "--visualize" => {
            visualize::run(request, destination)
        }
        _ => run(&args),
    };
    match outcome {
        Ok(value) => {
            eprintln!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let mut value = json!({"schema":"occb-model-report-v1","status":"failed","stage":error.stage,"message":error.message,"diagnostics":error.diagnostics});
            if let Value::Object(details) = error.details {
                value.as_object_mut().unwrap().extend(details);
            }
            eprintln!("{value}");
            ExitCode::FAILURE
        }
    }
}
fn run(args: &[OsString]) -> Result<Value, Failure> {
    let [request, destination] = args else {
        return Err(failure(
            "request",
            "usage: occt-model REQUEST.json|- NEW_OUTPUT_DIRECTORY",
        ));
    };
    let destination = Path::new(destination);
    if destination
        .try_exists()
        .map_err(|e| failure("publication", e))?
    {
        return Err(failure(
            "publication",
            "output directory already exists; choose a new directory",
        ));
    }
    // Decode the nested model through the migration/validation API, rather than
    // accepting an unchecked current/future schema via plain serde.
    let mut raw: Value = read_request(request)?;
    let model = ModelDocument::from_json(
        &raw.get("model")
            .ok_or_else(|| failure("request", "model is required"))?
            .to_string(),
    )
    .map_err(|e| model_failure("validation", e))?;
    raw["model"] = serde_json::to_value(model).map_err(|e| failure("request", e))?;
    let request: Request = serde_json::from_value(raw).map_err(|e| failure("request", e))?;
    build(request, destination)
}
fn apply_parameter_edits(graph: &mut InstanceGraph<'_>, edits: &[Edit]) -> Result<(), Failure> {
    let mut seen = HashSet::new();
    for edit in edits {
        if !seen.insert((&edit.instance, &edit.parameter)) {
            return Err(failure("edits", "duplicate instance/parameter edit"));
        }
        graph
            .set_override(&edit.instance, &edit.parameter, edit.value.clone())
            .map_err(|error| model_failure("edits", error))?;
    }
    Ok(())
}

fn build(request: Request, destination: &Path) -> Result<Value, Failure> {
    build_internal(request, destination, true)
}
// Edits defer their success marker until the revision and source metadata are saved.
fn build_internal(
    request: Request,
    destination: &Path,
    write_report: bool,
) -> Result<Value, Failure> {
    if request.schema != "occb-model-request-v1" {
        return Err(failure("request", "expected occb-model-request-v1"));
    }
    if request.outputs.is_empty() || request.outputs.len() > 10_000 || request.edits.len() > 10_000
    {
        return Err(failure(
            "request",
            "select 1..10000 outputs and at most 10000 parameter edits",
        ));
    }
    if let Some(renders) = &request.renders {
        renders
            .validate(request.outputs.len())
            .map_err(|e| failure("request", e))?;
    }
    let mut selected = HashSet::new();
    for output in &request.outputs {
        if !selected.insert(&output.instance) {
            return Err(failure("request", "select at most one output per instance"));
        }
    }
    let document = request.model;
    let pmi = match &request.step_pmi {
        None => None,
        Some(_) if !request.step => {
            return Err(failure("request", "step_pmi needs a STEP export"));
        }
        Some(id) => Some(
            document
                .drawings
                .iter()
                .find(|drawing| &drawing.id == id)
                .ok_or_else(|| failure("request", format!("unknown drawing '{id}'")))?,
        ),
    };
    let mut graph = document
        .instance_graph()
        .map_err(|e| model_failure("validation", e))?;
    graph
        .set_active_configuration(request.configuration.as_deref())
        .map_err(|e| model_failure("request", e))?;
    apply_parameter_edits(&mut graph, &request.edits)?;
    // A named configuration may resize driven patterns. Persist the base
    // instance and pattern definitions with the requested authoring edits.
    let base = graph
        .active_configuration()
        .is_some()
        .then(|| ModelDocument::from_graph(&graph));
    let session = Session::new().map_err(|e| failure("kernel", e))?;
    // Required failures are reported with the whole table below rather than
    // stopping at the first failing instance.
    let generation = graph
        .regenerate_all_reporting(&session)
        .map_err(|e| model_failure("regeneration", e))?;
    let mut outputs = Vec::new();
    for output in &request.outputs {
        let shape = generation
            .result(&output.instance)
            .and_then(|r| r.shape(&output.output))
            .ok_or_else(|| {
                failure(
                    "selection",
                    format!(
                        "missing generated output '{}/{}'",
                        output.instance, output.output
                    ),
                )
            })?;
        let bounds = session
            .exact_bounds(shape)
            .map_err(|e| failure("inspection", e))?;
        outputs.push(json!({"instance":output.instance,"output":output.output,
            "valid":session.is_valid(shape).map_err(|e| failure("inspection", e))?,
            "volume_mm3":session.volume(shape).map_err(|e| failure("inspection", e))?,
            "bounds_mm":{"min":[bounds.min.x,bounds.min.y,bounds.min.z],"max":[bounds.max.x,bounds.max.y,bounds.max.z]}}));
        let joints = report::fastened_joints(&session, &graph, &generation, output)
            .map_err(|e| model_failure("inspection", e))?;
        if !joints.is_empty() {
            outputs.last_mut().expect("just pushed")["fastened_joints"] = json!(joints);
        }
    }
    let verification = report::verification(&generation);
    let failed = report::required_failures(&graph, &generation)
        .map_err(|e| model_failure("verification", e))?;
    if !failed.is_empty() {
        return Err(Failure {
            stage: "regeneration",
            message: report::failure_message(&failed),
            diagnostics: json!([]),
            details: report::rejected(&document, &generation, verification, outputs, failed),
        });
    }
    // Preserve authoring metadata, drawings, and revision history while saving
    // edited overrides and refreshed driven patterns/instances from the graph.
    let refreshed = base.unwrap_or_else(|| ModelDocument::from_graph(&graph));
    let mut edited_document = document.clone();
    edited_document.instances = refreshed.instances;
    edited_document.patterns = refreshed.patterns;
    edited_document.generation_records.clear();
    let persisted = edited_document
        .to_json_pretty()
        .map_err(|e| model_failure("validation", e))?;
    let mut value = json!({"schema":"occb-model-report-v1","status":"built",
        "feature_states":report::feature_states(&document),
        "model_schema":CURRENT_SCHEMA_VERSION,"generated_variants":generation.generated_variants(),
        "outputs":outputs,"verification":verification,"artifacts":{"model":"model.json"},
        "preview_quality":"sampled; visual review only"});
    if let Some(configuration) = graph.active_configuration() {
        value["configuration"] = json!(configuration);
    }
    // Exclusive creation prevents overwriting previous accepted builds. On any
    // write failure remove only the directory this invocation created.
    fs::create_dir(destination).map_err(|e| failure("publication", e))?;
    // Whether the drawing's latest release still covers the model, by the
    // document's revision ledger.
    let pmi = pmi
        .map(|drawing| {
            document
                .drawing_release_status(&drawing.id)
                .map(|status| (drawing, status))
        })
        .transpose()
        .map_err(|e| model_failure("validation", e))?;
    let published = publish(
        &request.outputs,
        request.step.then_some(pmi),
        request.stl,
        request.preview,
        request.renders.as_ref(),
        request.dxf.as_ref(),
        destination,
        &session,
        &graph,
        &generation,
        &persisted,
        &mut value,
        write_report && !request.preview,
    );
    if published.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    published?;
    if request.preview {
        let annotated = visualize::write(
            &edited_document,
            &request.outputs,
            request.configuration.as_deref(),
            true,
            &visualize::ViewOptions::default(),
            destination,
            false,
        );
        match annotated {
            Ok(annotated) => {
                for (key, path) in annotated["artifacts"].as_object().unwrap() {
                    if key != "model" {
                        value["artifacts"][key] = path.clone();
                    }
                }
                value["artifacts"]["viewer"] = json!("viewer.html");
                value["artifacts"]["view_data"] = json!("view.json");
                if write_report {
                    fs::write(
                        destination.join("report.json"),
                        serde_json::to_string_pretty(&value)
                            .map_err(|e| failure("publication", e))?,
                    )
                    .map_err(|e| failure("publication", e))?;
                }
            }
            Err(error) => {
                let _ = fs::remove_dir_all(destination);
                return Err(error);
            }
        }
    }
    Ok(value)
}
#[allow(clippy::too_many_arguments)]
fn publish(
    outputs: &[InstanceOutputRef],
    step: Option<Option<(&DrawingDefinition, DrawingReleaseStatus)>>,
    stl: bool,
    previews: bool,
    renders: Option<&render::RenderOptions>,
    dxf: Option<&DxfOptions>,
    destination: &Path,
    session: &Session,
    graph: &InstanceGraph<'_>,
    generation: &GraphRegeneration<'_>,
    persisted: &str,
    value: &mut Value,
    write_report: bool,
) -> Result<(), Failure> {
    let selected = OutputSet::Explicit(outputs.to_vec());
    let stepped = step.is_some();
    match step {
        None => {}
        Some(None) => {
            graph
                .export_step(
                    session,
                    generation,
                    destination.join("parts.step"),
                    "AI model",
                    &selected,
                )
                .map_err(|e| model_failure("export", e))?;
        }
        Some(Some((drawing, release))) => {
            let report = drawing
                .export_step_pmi(
                    graph,
                    session,
                    generation,
                    destination.join("parts.step"),
                    "AI model",
                    &selected,
                )
                .map_err(|e| model_failure("export", e))?;
            value["pmi"] = json!({
                "drawing": drawing.id,
                "release": release,
                "verified": report.verified(),
                "complete": report.complete(),
                "report": report,
            });
        }
    }
    if stepped {
        value["artifacts"]["step"] = json!("parts.step");
    }
    for (index, output) in outputs.iter().enumerate() {
        let shape = generation
            .result(&output.instance)
            .unwrap()
            .shape(&output.output)
            .unwrap();
        if stl {
            let filename = format!("{:04}.stl", index + 1);
            session
                .save_stl(shape, destination.join(&filename), StlOptions::default())
                .map_err(|e| failure("export", e))?;
            value["outputs"][index]["stl"] = json!(filename);
        }
        if let Some(options) = dxf {
            let filename = format!("{:04}.dxf", index + 1);
            let (text, report) = occt_parametric::dxf_export::output_to_dxf(
                session,
                graph,
                generation,
                output,
                options.face.as_ref(),
                options.bend_lines,
            )
            .map_err(|e| model_failure("export", e))?;
            fs::write(destination.join(&filename), text).map_err(|e| failure("publication", e))?;
            let mut entry = serde_json::to_value(report).map_err(|e| failure("publication", e))?;
            entry["file"] = json!(filename);
            value["outputs"][index]["dxf"] = entry;
        }
        if previews {
            let filename = format!("{:04}.svg", index + 1);
            let svg = preview::svg(session, shape).map_err(|e| failure("preview", e))?;
            fs::write(destination.join(&filename), svg).map_err(|e| failure("publication", e))?;
            value["outputs"][index]["preview"] = json!(filename);
        }
    }
    if let Some(options) = renders {
        render_outputs(
            session,
            graph,
            generation,
            outputs,
            options,
            destination,
            value,
        )?;
    }
    fs::write(destination.join("model.json"), persisted).map_err(|e| failure("publication", e))?;
    if write_report {
        fs::write(
            destination.join("report.json"),
            serde_json::to_string_pretty(value).map_err(|e| failure("publication", e))?,
        )
        .map_err(|e| failure("publication", e))?;
    }
    Ok(())
}
/// Writes each output's renders and lists them under `outputs[i].renders`.
fn render_outputs(
    session: &Session,
    graph: &InstanceGraph<'_>,
    generation: &GraphRegeneration<'_>,
    outputs: &[InstanceOutputRef],
    options: &render::RenderOptions,
    destination: &Path,
    value: &mut Value,
) -> Result<(), Failure> {
    for (index, output) in outputs.iter().enumerate() {
        let shape = generation
            .result(&output.instance)
            .and_then(|r| r.shape(&output.output))
            .ok_or_else(|| failure("render", "missing generated output"))?;
        let bend_lines = flat_bend_lines(graph, output).map_err(|e| model_failure("render", e))?;
        let images = render::write(session, shape, options, index, destination, &bend_lines)
            .map_err(|e| failure("render", e))?;
        value["outputs"][index]["renders"] = json!(images);
    }
    if options.scene {
        let parts = outputs
            .iter()
            .map(|output| {
                generation
                    .result(&output.instance)
                    .and_then(|r| r.shape(&output.output))
                    .map(|shape| (format!("{}/{}", output.instance, output.output), shape))
                    .ok_or_else(|| failure("render", "missing generated output"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        value["scene"] = render::write_scene(session, &parts, options, destination)
            .map_err(|e| failure("render", e))?;
    }
    value["render_quality"] = json!("tessellated; visual review only");
    Ok(())
}
use occt_parametric::dxf_export::flat_bend_lines;
#[cfg(test)]
#[path = "model/tests/mod.rs"]
mod tests;
