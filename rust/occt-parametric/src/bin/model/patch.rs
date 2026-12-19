//! Guarded edits by family/entity identity, followed by verified generation.
use super::*;
use std::collections::HashMap;
#[path = "patch/assembly_edits.rs"]
mod assembly_edits;
#[path = "patch/components.rs"]
mod components;
#[path = "patch/configurations.rs"]
mod configurations;
#[path = "patch/mate_repair.rs"]
mod mate_repair;
#[path = "patch/references.rs"]
mod references;
#[path = "patch/sketch.rs"]
pub(super) mod sketch;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PatchRequest {
    schema: String,
    model: ModelDocument,
    changes: Vec<Change>,
    outputs: Vec<InstanceOutputRef>,
    /// Evaluate and export this named assembly configuration for the request.
    configuration: Option<String>,
    #[serde(default)]
    edits: Vec<Edit>,
    revision: RevisionMetadata,
    /// Interface checks required before publishing this edit.
    #[serde(default)]
    #[schemars(length(max = references::MAX_CHECKS))]
    reference_checks: Vec<references::ReferenceCheck>,
    /// Additional named configurations that must regenerate and pass verification.
    configuration_checks: Option<configurations::ConfigurationChecks>,
    /// Solve the candidate's mates by moving only these guarded instances.
    placement_solve: Option<assembly_edits::Solve>,
    /// Solve and verify each named configuration independently before acceptance.
    configuration_placement_solves: Option<assembly_edits::ConfigurationSolves>,
    #[serde(default)]
    source: Option<Source>,
    #[serde(default = "yes")]
    step: bool,
    #[serde(default)]
    stl: bool,
    #[serde(default = "yes")]
    preview: bool,
    /// Shaded PNG renders, as for builds; previews render the candidate.
    #[serde(default)]
    renders: Option<render::RenderOptions>,
}
#[derive(Deserialize, serde::Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Source {
    build_id: String,
    model_sha256: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    EditSketch {
        family: String,
        feature: String,
        expected: Box<SketchDefinition>,
        changes: Vec<sketch::SketchChange>,
    },
    CheckoutFeature {
        family: String,
        expected: FeatureHistory,
        head: Option<String>,
    },
    SuppressFeature {
        family: String,
        feature: String,
        expected: FeatureHistory,
        suppressed: bool,
    },
    MoveFeature {
        family: String,
        feature: String,
        expected: Vec<String>,
        after: Option<String>,
    },
    /// A bookmark, branch or merge action on the family's timeline (schema
    /// 185), guarded by its whole history and feature order. It must be the
    /// family's only change in the transaction.
    Timeline {
        family: String,
        expected: Box<FeatureHistory>,
        expected_order: Vec<String>,
        timeline: TimelineAction,
    },
    AddFeature {
        family: String,
        feature: Box<FeatureDefinition>,
    },
    ReplaceFeature {
        family: String,
        expected: Box<FeatureDefinition>,
        feature: Box<FeatureDefinition>,
    },
    RemoveFeature {
        family: String,
        expected: Box<FeatureDefinition>,
    },
    AddParameter {
        family: String,
        parameter: Box<ParameterDefinition>,
    },
    AddRequirement {
        family: String,
        requirement: Box<Requirement>,
    },
    AddReference {
        family: String,
        reference: Box<NamedReference>,
    },
    ReplaceReference {
        family: String,
        expected: Box<NamedReference>,
        reference: Box<NamedReference>,
    },
    RemoveReference {
        family: String,
        expected: Box<NamedReference>,
    },
    AddDatum {
        family: String,
        datum: Box<DatumDefinition>,
    },
    ReplaceDatum {
        family: String,
        expected: Box<DatumDefinition>,
        datum: Box<DatumDefinition>,
    },
    RemoveDatum {
        family: String,
        expected: Box<DatumDefinition>,
    },
    AddConfiguration {
        configuration: Box<Configuration>,
    },
    ReplaceConfiguration {
        expected: Box<Configuration>,
        configuration: Box<Configuration>,
    },
    RemoveConfiguration {
        expected: Box<Configuration>,
    },
    ReplacePlacement {
        instance: String,
        expected: Box<Placement>,
        placement: Box<Placement>,
    },
    AddRelationship {
        relationship: Box<AssemblyRelationship>,
    },
    ReplaceRelationship {
        expected: Box<AssemblyRelationship>,
        relationship: Box<AssemblyRelationship>,
    },
    RemoveRelationship {
        expected: Box<AssemblyRelationship>,
    },
    /// Register a supplied family without adding an instance to the assembly.
    AddFamily {
        definition: Box<FamilyDefinition>,
    },
    /// Swap an independent component and map its assembly datum references.
    ReplaceComponent {
        instance: String,
        expected: Box<InstanceNode>,
        family: String,
        datum_map: std::collections::BTreeMap<String, String>,
        /// Replacement instance overrides. Existing overrides are kept when omitted.
        overrides: Option<HashMap<String, ParameterValue>>,
    },
}
/// What a timeline change does.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TimelineAction {
    /// Save the current head and suppressions under a name.
    Bookmark {
        name: String,
    },
    DeleteBookmark {
        name: String,
    },
    /// Restore a bookmark's head and suppressions.
    CheckoutBookmark {
        name: String,
    },
    /// Store a branch continuing after `base` (from the start when absent)
    /// as the active branch does now.
    CreateBranch {
        name: String,
        #[serde(default)]
        base: Option<String>,
    },
    /// Make a stored branch active, storing the active one.
    SwitchBranch {
        name: String,
    },
    DeleteBranch {
        name: String,
    },
    /// Append the stored branch's features the active branch lacks.
    MergeBranch {
        name: String,
    },
}
impl Change {
    fn identity(&self) -> (Option<&str>, &str, &str) {
        match self {
            Self::Timeline { family, .. } => (Some(family), "timeline", "timeline"),
            Self::CheckoutFeature { family, .. } => (Some(family), "checkout", "head"),
            Self::SuppressFeature {
                family, feature, ..
            } => (Some(family), "suppression", feature),
            Self::MoveFeature {
                family, feature, ..
            } => (Some(family), "order", feature),
            Self::EditSketch {
                family, feature, ..
            } => (Some(family), "feature", feature),
            Self::AddFeature { family, feature }
            | Self::ReplaceFeature {
                family, feature, ..
            } => (Some(family), "feature", &feature.id),
            Self::RemoveFeature { family, expected } => (Some(family), "feature", &expected.id),
            Self::AddParameter { family, parameter } => (Some(family), "parameter", &parameter.id),
            Self::AddRequirement {
                family,
                requirement,
            } => (Some(family), "requirement", &requirement.id),
            Self::AddReference { family, reference }
            | Self::ReplaceReference {
                family, reference, ..
            } => (Some(family), "reference", &reference.name),
            Self::RemoveReference { family, expected } => {
                (Some(family), "reference", &expected.name)
            }
            Self::AddDatum { family, datum } | Self::ReplaceDatum { family, datum, .. } => {
                (Some(family), "datum", &datum.id)
            }
            Self::RemoveDatum { family, expected } => (Some(family), "datum", &expected.id),
            Self::AddConfiguration { configuration }
            | Self::ReplaceConfiguration { configuration, .. } => {
                (None, "configuration", &configuration.id)
            }
            Self::RemoveConfiguration { expected } => (None, "configuration", &expected.id),
            Self::ReplacePlacement { instance, .. } => (None, "placement", instance),
            Self::AddRelationship { relationship } => (None, "relationship", &relationship.id),
            Self::ReplaceRelationship { expected, .. } | Self::RemoveRelationship { expected } => {
                (None, "relationship", &expected.id)
            }
            Self::AddFamily { definition } => (None, "family", &definition.id),
            Self::ReplaceComponent { instance, .. } => (None, "component", instance),
        }
    }
}
pub fn run(path: &OsString, destination: &OsString) -> Result<Value, Failure> {
    load(path, destination, false)
}
pub fn preview(path: &OsString, destination: &OsString) -> Result<Value, Failure> {
    load(path, destination, true)
}
fn load(path: &OsString, destination: &OsString, preview: bool) -> Result<Value, Failure> {
    let mut raw: Value = read_request(path)?;
    let model = ModelDocument::from_json(
        &raw.get("model")
            .ok_or_else(|| failure("request", "model is required"))?
            .to_string(),
    )
    .map_err(|e| model_failure("validation", e))?;
    raw["model"] = serde_json::to_value(model).map_err(|e| failure("request", e))?;
    let request: PatchRequest = serde_json::from_value(raw).map_err(|e| failure("request", e))?;
    edit(request, Path::new(destination), preview)
}
fn edit(request: PatchRequest, destination: &Path, preview: bool) -> Result<Value, Failure> {
    if request.schema != "occb-model-edit-v1"
        || request.changes.len() > 10000
        || request.edits.len() > 10000
        || (request.changes.is_empty()
            && request.edits.is_empty()
            && request.placement_solve.is_none()
            && request.configuration_placement_solves.is_none())
    {
        return Err(failure(
            "request",
            "expected occb-model-edit-v1 with changes, parameter edits, or a placement solve",
        ));
    }
    if request.reference_checks.len() > references::MAX_CHECKS {
        return Err(failure(
            "request",
            "at most 256 reference checks are supported",
        ));
    }
    if let Some(source) = &request.source {
        let hex = |s: &str, n| {
            s.len() == n
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        if !hex(&source.build_id, 32) || !hex(&source.model_sha256, 64) {
            return Err(failure("request", "invalid source build ID or SHA-256"));
        }
    }
    let original = request.model;
    let configuration_selection = if let Some(solves) = &request.configuration_placement_solves {
        if request.placement_solve.is_some() {
            return Err(failure(
                "request",
                "use either placement_solve or configuration_placement_solves in an edit",
            ));
        }
        solves.guard(&original)?;
        Some(configurations::ConfigurationChecks::with_solves(
            request.configuration_checks,
            solves,
        )?)
    } else {
        request.configuration_checks
    };
    if let Some(solve) = &request.placement_solve {
        solve.guard(&original, request.configuration.as_deref())?;
    }
    let mut edited = original.clone();
    apply(&mut edited, &request.changes)?;
    let replacements = components::Replacements::from_changes(&original, &request.changes);
    let configuration_selection =
        if replacements.is_some() && !edited.assembly.configurations.is_empty() {
            Some(configurations::ConfigurationChecks::including(
                configuration_selection,
                edited
                    .assembly
                    .configurations
                    .iter()
                    .map(|entry| entry.id.as_str()),
            )?)
        } else {
            configuration_selection
        };
    if edited == original
        && request.edits.is_empty()
        && request.placement_solve.is_none()
        && request.configuration_placement_solves.is_none()
    {
        return Err(failure("revision", "edit makes no semantic changes"));
    }
    // Validate revision identity before kernel/export work; the final record is
    // made from the actual saved result, including parameter/pattern changes.
    if request.revision.id.trim().is_empty()
        || request.revision.author.trim().is_empty()
        || request.revision.recorded_at.trim().is_empty()
        || request.revision.message.trim().is_empty()
        || original
            .revisions
            .iter()
            .any(|r| r.metadata.id == request.revision.id)
    {
        return Err(failure(
            "revision",
            "revision metadata must be nonempty with a new stable ID",
        ));
    }
    edited
        .to_json_pretty()
        .map_err(|e| model_failure("validation", e))?;
    if preview {
        if request.edits.len() > 10000
            || request.outputs.is_empty()
            || request.outputs.len() > 10000
        {
            return Err(failure(
                "request",
                "preview requires 1..10000 outputs and at most 10000 parameter edits",
            ));
        }
        if request
            .outputs
            .iter()
            .map(|o| &o.instance)
            .collect::<HashSet<_>>()
            .len()
            != request.outputs.len()
        {
            return Err(failure("request", "select at most one output per instance"));
        }
        if let Some(renders) = &request.renders {
            renders
                .validate(request.outputs.len())
                .map_err(|e| failure("request", e))?;
        }
    }
    let (checks, configuration_checks, assembly, configuration_solves) = if preview
        || !request.reference_checks.is_empty()
        || configuration_selection.is_some()
        || request.configuration.is_some()
        || request.placement_solve.is_some()
        || !edited.assembly.relationships.is_empty()
    {
        let mut graph = edited
            .instance_graph()
            .map_err(|e| model_failure("validation", e))?;
        graph
            .set_active_configuration(request.configuration.as_deref())
            .map_err(|e| model_failure("request", e))?;
        apply_parameter_edits(&mut graph, &request.edits)?;
        let mates = assembly_edits::affected_relationships(
            &graph,
            &request.changes,
            request.placement_solve.as_ref(),
            request.configuration_placement_solves.as_ref(),
        );
        let configuration_solves = request
            .configuration_placement_solves
            .as_ref()
            .map(|solves| solves.evaluate(&mut graph))
            .transpose()?;
        let repair_source = preview.then_some(&original);
        let assembly = assembly_edits::evaluate(
            &mut graph,
            request.placement_solve.as_ref(),
            &mates,
            repair_source,
        )?;
        let checks = references::evaluate(&graph, &request.reference_checks)?;
        let configurations = configuration_selection
            .as_ref()
            .map(|selection| {
                selection.evaluate(
                    &edited,
                    &graph,
                    &request.reference_checks,
                    &mates,
                    repair_source,
                    replacements.as_ref(),
                )
            })
            .transpose()?;
        if preview || request.placement_solve.is_some() || configuration_solves.is_some() {
            let refreshed = ModelDocument::from_graph(&graph);
            edited.instances = refreshed.instances;
            edited.patterns = refreshed.patterns;
            edited.assembly.configurations = refreshed.assembly.configurations;
        }
        (
            Some(checks),
            configurations,
            Some(assembly),
            configuration_solves,
        )
    } else {
        (None, None, None, None)
    };
    let attach = |report: &mut Value| {
        if let Some(checks) = &checks {
            checks.attach(report);
        }
        if let Some(configurations) = &configuration_checks {
            configurations.attach(report);
        }
        if let Some(assembly) = &assembly {
            assembly.attach(report);
        }
        if let Some(solves) = &configuration_solves {
            solves.attach(report);
        }
    };
    let attach_failure = |mut error: Failure| {
        if error.details.is_null() {
            error.details = json!({});
        }
        attach(&mut error.details);
        error
    };
    let solves_passed = configuration_solves
        .as_ref()
        .is_none_or(|solves| solves.passed);
    let references_passed = checks.as_ref().is_none_or(|checks| checks.passed);
    let configurations_passed = configuration_checks
        .as_ref()
        .is_none_or(|checks| checks.passed);
    let mates_passed = assembly
        .as_ref()
        .is_none_or(assembly_edits::Results::passed);
    if preview {
        let mut report = visualize::write(
            &edited,
            &request.outputs,
            request.configuration.as_deref(),
            true,
            &visualize::ViewOptions::default(),
            destination,
            true,
        )
        .map_err(attach_failure)?;
        attach(&mut report);
        report["status"] = json!("previewed");
        report["feature_states"] = report::feature_states(&edited);
        report["accepted"] = json!(false);
        report["source"] = json!(request.source);
        if let Some(configuration) = &request.configuration {
            report["configuration"] = json!(configuration);
        }
        if let Some(options) = &request.renders
            && references_passed
            && configurations_passed
            && mates_passed
            && solves_passed
        {
            // The candidate is regenerated once more for its renders; the
            // accepted build stays untouched either way.
            let rendered = (|| {
                let session = Session::new().map_err(|e| failure("kernel", e))?;
                // `edited` now carries the candidate's overrides.
                let mut graph = edited
                    .instance_graph()
                    .map_err(|e| model_failure("validation", e))?;
                graph
                    .set_active_configuration(request.configuration.as_deref())
                    .map_err(|e| model_failure("request", e))?;
                let generation = graph
                    .regenerate_all(&session)
                    .map_err(|e| model_failure("regeneration", e))?;
                render_outputs(
                    &session,
                    &graph,
                    &generation,
                    &request.outputs,
                    options,
                    destination,
                    &mut report,
                )
            })();
            if rendered.is_err() {
                let _ = fs::remove_dir_all(destination);
            }
            rendered.map_err(attach_failure)?;
        }
        let publication = fs::write(
            destination.join("report.json"),
            serde_json::to_string_pretty(&report).map_err(|e| failure("publication", e))?,
        )
        .map_err(|e| failure("publication", e));
        if publication.is_err() {
            let _ = fs::remove_dir_all(destination);
        }
        publication?;
        return Ok(report);
    }
    if !solves_passed {
        return Err(attach_failure(failure(
            "placement_solve",
            "one or more configuration placement solves failed",
        )));
    }
    if let Some(assembly) = &assembly
        && let Some(error) = assembly.rejection()
    {
        return Err(attach_failure(error));
    }
    if !references_passed {
        return Err(attach_failure(failure(
            "references",
            "required references need repair before applying the edit",
        )));
    }
    if !configurations_passed {
        return Err(attach_failure(failure(
            "configurations",
            "one or more required configurations failed",
        )));
    }
    let built = build_internal(
        Request {
            schema: "occb-model-request-v1".into(),
            model: edited,
            outputs: request.outputs,
            configuration: request.configuration,
            edits: request.edits,
            step: request.step,
            step_pmi: None,
            stl: request.stl,
            preview: request.preview,
            renders: request.renders,
            dxf: None,
        },
        destination,
        false,
    );
    let mut report = built.map_err(attach_failure)?;
    attach(&mut report);
    let finish = (|| {
        let mut saved = ModelDocument::from_json(
            &fs::read_to_string(destination.join("model.json"))
                .map_err(|e| failure("publication", e))?,
        )
        .map_err(|e| model_failure("validation", e))?;
        let revision = saved
            .record_revision(&original, request.revision)
            .map_err(|e| model_failure("revision", e))?
            .clone();
        fs::write(
            destination.join("changes.json"),
            serde_json::to_string_pretty(&revision).map_err(|e| failure("publication", e))?,
        )
        .map_err(|e| failure("publication", e))?;
        fs::write(
            destination.join("model.json"),
            saved
                .to_json_pretty()
                .map_err(|e| model_failure("validation", e))?,
        )
        .map_err(|e| failure("publication", e))?;
        report["revision"] = json!(revision.metadata);
        report["change_count"] = json!(revision.changes.len());
        report["source"] = json!(request.source);
        report["artifacts"]["changes"] = json!("changes.json");
        fs::write(
            destination.join("report.json"),
            serde_json::to_string_pretty(&report).map_err(|e| failure("publication", e))?,
        )
        .map_err(|e| failure("publication", e))?;
        Ok(report)
    })();
    if finish.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    finish
}
fn apply_guarded_entity<T: Clone + PartialEq>(
    entities: &mut Vec<T>,
    kind: &str,
    id: &str,
    identity: impl Fn(&T) -> &str,
    expected: Option<&T>,
    replacement: Option<&T>,
) -> Result<(), Failure> {
    let index = entities.iter().position(|entry| identity(entry) == id);
    match (index, expected, replacement) {
        (Some(index), Some(expected), Some(replacement)) if &entities[index] == expected => {
            entities[index] = replacement.clone();
        }
        (Some(index), Some(expected), None) if &entities[index] == expected => {
            entities.remove(index);
        }
        (Some(_), None, _) => {
            return Err(failure("conflict", format!("{kind} '{id}' already exists")));
        }
        (None, None, Some(replacement)) => {
            entities.push(replacement.clone());
        }
        (None, Some(_), _) => {
            return Err(failure(
                "conflict",
                format!("expected {kind} '{id}' is missing"),
            ));
        }
        _ => {
            return Err(failure(
                "conflict",
                format!("{kind} '{id}' differs from expected snapshot"),
            ));
        }
    }
    Ok(())
}
fn apply(model: &mut ModelDocument, changes: &[Change]) -> Result<(), Failure> {
    for change in changes {
        if let Change::AddFamily { definition } = change {
            components::add_family(model, definition)?;
        }
    }
    let families = std::iter::once(&model.family)
        .chain(&model.additional_families)
        .map(|f| f.id.as_str())
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut groups = HashMap::<&str, Vec<&Change>>::new();
    let mut placements = Vec::new();
    let mut replacements = Vec::new();
    for change in changes {
        let (family, kind, id) = change.identity();
        if let Some(family) = family
            && !families.contains(family)
        {
            return Err(failure("patch", format!("unknown family '{family}'")));
        }
        if !seen.insert((family, kind, id)) {
            let scope = family.map_or_else(String::new, |family| format!(" in family '{family}'"));
            return Err(failure(
                "patch",
                format!("duplicate edit for {kind} '{id}'{scope}"),
            ));
        }
        let Some(family) = family else {
            match change {
                Change::ReplacePlacement { .. } => placements.push(change),
                Change::AddFamily { .. } => {}
                Change::ReplaceComponent { .. } => replacements.push(change),
                Change::AddRelationship { .. }
                | Change::ReplaceRelationship { .. }
                | Change::RemoveRelationship { .. } => {
                    assembly_edits::apply_relationship(
                        &mut model.assembly.relationships,
                        id,
                        change,
                    )?;
                }
                _ => configurations::apply(&mut model.assembly.configurations, id, change)?,
            }
            continue;
        };
        if let Change::ReplaceFeature {
            expected, feature, ..
        } = change
            && expected.id != feature.id
        {
            return Err(failure("patch", "replacement must preserve the feature ID"));
        }
        if let Change::ReplaceReference {
            expected,
            reference,
            ..
        } = change
            && expected.name != reference.name
        {
            return Err(failure(
                "patch",
                "replacement must preserve the reference name",
            ));
        }
        if let Change::ReplaceDatum {
            expected, datum, ..
        } = change
            && expected.id != datum.id
        {
            return Err(failure("patch", "replacement must preserve the datum ID"));
        }
        groups.entry(family).or_default().push(change);
    }
    for family in std::iter::once(&mut model.family).chain(&mut model.additional_families) {
        if let Some(changes) = groups.get(family.id.as_str())
            && apply_family(family, changes)?
        {
            family.version = family
                .version
                .checked_add(1)
                .ok_or_else(|| failure("patch", "family version overflow"))?;
        }
    }
    for change in replacements {
        components::replace(model, change)?;
    }
    assembly_edits::apply_placements(model, &placements)
}
fn apply_family(family: &mut FamilyDefinition, changes: &[&Change]) -> Result<bool, Failure> {
    if let Some(Change::Timeline {
        expected,
        expected_order,
        timeline,
        ..
    }) = changes
        .iter()
        .find(|c| matches!(c, Change::Timeline { .. }))
    {
        if changes.len() != 1 {
            return Err(failure(
                "request",
                "a timeline change must be the family's only change in the transaction",
            ));
        }
        return apply_timeline(family, expected, expected_order, timeline);
    }
    let mut changed = false;
    // All guards compare against the same original snapshot, before any mutation.
    let original_history = family.history.clone();
    let original_order = family
        .features
        .iter()
        .map(|f| f.id.clone())
        .collect::<Vec<_>>();
    for change in changes {
        match change {
            Change::CheckoutFeature { expected, .. } | Change::SuppressFeature { expected, .. }
                if expected != &original_history =>
            {
                return Err(failure(
                    "conflict",
                    "feature history differs from expected snapshot",
                ));
            }
            Change::MoveFeature { expected, .. } if expected != &original_order => {
                return Err(failure(
                    "conflict",
                    "feature order differs from expected snapshot",
                ));
            }
            _ => {}
        }
    }
    let mut modifications = changes
        .iter()
        .filter_map(|c| match c {
            Change::EditSketch { feature, .. } => Some((feature.as_str(), *c)),
            Change::ReplaceFeature { expected, .. } | Change::RemoveFeature { expected, .. } => {
                Some((expected.id.as_str(), *c))
            }
            _ => None,
        })
        .collect::<HashMap<_, _>>();
    let mut features = Vec::with_capacity(family.features.len() + changes.len());
    let feature_ids = family
        .features
        .iter()
        .map(|f| f.id.clone())
        .collect::<HashSet<_>>();
    for mut feature in family.features.drain(..) {
        match modifications.remove(feature.id.as_str()) {
            Some(Change::EditSketch {
                expected, changes, ..
            }) => {
                let sketch = match &mut feature.operation {
                    FeatureOperation::SketchFace(SketchFaceOperation { sketch })
                    | FeatureOperation::SketchWire(SketchWireOperation { sketch })
                    | FeatureOperation::SketchOpenWire(SketchOpenWireOperation { sketch }) => {
                        sketch
                    }
                    _ => {
                        return Err(failure(
                            "patch",
                            format!("feature '{}' is not a sketch", feature.id),
                        ));
                    }
                };
                if sketch.as_ref() != expected.as_ref() {
                    return Err(failure(
                        "conflict",
                        format!(
                            "sketch feature '{}' differs from expected snapshot",
                            feature.id
                        ),
                    ));
                }
                sketch::apply(sketch, changes)?;
                changed |= sketch.as_ref() != expected.as_ref();
                features.push(feature);
            }
            Some(Change::ReplaceFeature {
                expected,
                feature: replacement,
                ..
            }) => {
                if &feature != expected.as_ref() {
                    return Err(failure(
                        "conflict",
                        format!(
                            "feature '{}' in family '{}' differs from expected snapshot",
                            feature.id, family.id
                        ),
                    ));
                }
                changed |= &feature != replacement.as_ref();
                features.push(replacement.as_ref().clone());
            }
            Some(Change::RemoveFeature { expected, .. }) => {
                changed = true;
                if &feature != expected.as_ref() {
                    return Err(failure(
                        "conflict",
                        format!(
                            "feature '{}' in family '{}' differs from expected snapshot",
                            feature.id, family.id
                        ),
                    ));
                }
            }
            _ => features.push(feature),
        }
    }
    if let Some(id) = modifications.keys().min() {
        return Err(failure(
            "conflict",
            format!(
                "expected feature '{id}' is missing in family '{}'",
                family.id
            ),
        ));
    }
    let mut parameter_ids = family
        .parameters
        .iter()
        .map(|p| p.id.clone())
        .chain(family.derived_parameters.iter().map(|p| p.id.clone()))
        .chain(
            family
                .derived_vector_parameters
                .iter()
                .map(|p| p.id.clone()),
        )
        .collect::<HashSet<_>>();
    let mut requirement_ids = family
        .requirements
        .iter()
        .map(|r| r.id.clone())
        .collect::<HashSet<_>>();
    for change in changes {
        let (expected, replacement) = match change {
            Change::ReplaceReference {
                expected,
                reference,
                ..
            } => (expected.as_ref(), Some(reference.as_ref())),
            Change::RemoveReference { expected, .. } => (expected.as_ref(), None),
            _ => continue,
        };
        let index = family
            .references
            .iter()
            .position(|r| r.name == expected.name)
            .ok_or_else(|| {
                failure(
                    "conflict",
                    format!("reference '{}' is missing", expected.name),
                )
            })?;
        if &family.references[index] != expected {
            return Err(failure(
                "conflict",
                format!(
                    "reference '{}' differs from expected snapshot",
                    expected.name
                ),
            ));
        }
        if let Some(reference) = replacement {
            changed |= reference != expected;
            family.references[index] = reference.clone();
        } else {
            family.references.remove(index);
            changed = true;
        }
    }
    for change in changes {
        let (expected, replacement) = match change {
            Change::ReplaceDatum {
                expected, datum, ..
            } => (expected.as_ref(), Some(datum.as_ref())),
            Change::RemoveDatum { expected, .. } => (expected.as_ref(), None),
            _ => continue,
        };
        let index = family
            .datums
            .iter()
            .position(|d| d.id == expected.id)
            .ok_or_else(|| failure("conflict", format!("datum '{}' is missing", expected.id)))?;
        if &family.datums[index] != expected {
            return Err(failure(
                "conflict",
                format!("datum '{}' differs from expected snapshot", expected.id),
            ));
        }
        if let Some(datum) = replacement {
            changed |= datum != expected;
            family.datums[index] = datum.clone();
        } else {
            family.datums.remove(index);
            changed = true;
        }
    }
    let mut datum_ids = family
        .datums
        .iter()
        .map(|d| d.id.clone())
        .collect::<HashSet<_>>();
    let mut reference_names = family
        .references
        .iter()
        .map(|r| r.name.clone())
        .collect::<HashSet<_>>();
    for change in changes {
        match change {
            Change::AddFeature { feature, .. } => {
                if feature_ids.contains(&feature.id) {
                    return Err(failure(
                        "conflict",
                        format!("feature '{}' already exists", feature.id),
                    ));
                }
                changed = true;
                features.push(feature.as_ref().clone());
            }
            Change::AddParameter { parameter, .. } => {
                if !parameter_ids.insert(parameter.id.clone()) {
                    return Err(failure(
                        "conflict",
                        format!("parameter '{}' already exists", parameter.id),
                    ));
                }
                changed = true;
                family.parameters.push(parameter.as_ref().clone());
            }
            Change::AddRequirement { requirement, .. } => {
                if !requirement_ids.insert(requirement.id.clone()) {
                    return Err(failure(
                        "conflict",
                        format!("requirement '{}' already exists", requirement.id),
                    ));
                }
                changed = true;
                family.requirements.push(requirement.as_ref().clone());
            }
            Change::AddDatum { datum, .. } => {
                if !datum_ids.insert(datum.id.clone()) {
                    return Err(failure(
                        "conflict",
                        format!("datum '{}' already exists", datum.id),
                    ));
                }
                changed = true;
                family.datums.push(datum.as_ref().clone());
            }
            Change::AddReference { reference, .. } => {
                if !reference_names.insert(reference.name.clone()) {
                    return Err(failure(
                        "conflict",
                        format!("reference '{}' already exists", reference.name),
                    ));
                }
                changed = true;
                family.references.push(reference.as_ref().clone());
            }
            _ => {}
        }
    }
    family.features = features;
    for change in changes {
        match change {
            Change::CheckoutFeature { head, .. } => {
                changed |= family.history.head != *head;
                family
                    .checkout_feature(head.clone())
                    .map_err(|e| model_failure("patch", e))?;
            }
            Change::SuppressFeature {
                feature,
                suppressed,
                ..
            } => {
                changed |= family.history.suppressed.contains(feature) != *suppressed;
                family
                    .set_feature_suppressed(feature, *suppressed)
                    .map_err(|e| model_failure("patch", e))?;
            }
            Change::MoveFeature { feature, after, .. } => {
                let before = family.features.clone();
                family
                    .move_feature(feature, after.as_deref())
                    .map_err(|e| model_failure("patch", e))?;
                changed |= family.features != before;
            }
            _ => {}
        }
    }
    Ok(changed)
}

/// One guarded bookmark, branch or merge action.
fn apply_timeline(
    family: &mut FamilyDefinition,
    expected: &FeatureHistory,
    expected_order: &[String],
    action: &TimelineAction,
) -> Result<bool, Failure> {
    let order: Vec<&str> = family.features.iter().map(|f| f.id.as_str()).collect();
    if &family.history != expected || order != expected_order {
        return Err(failure(
            "conflict",
            "feature history or order differs from expected snapshot",
        ));
    }
    let before = (family.features.clone(), family.history.clone());
    let patch = |e| model_failure("patch", e);
    match action {
        TimelineAction::Bookmark { name } => family.bookmark_timeline(name).map_err(patch)?,
        TimelineAction::DeleteBookmark { name } => family.delete_bookmark(name).map_err(patch)?,
        TimelineAction::CheckoutBookmark { name } => {
            family.checkout_bookmark(name).map_err(patch)?
        }
        TimelineAction::CreateBranch { name, base } => {
            family.create_branch(name, base.as_deref()).map_err(patch)?
        }
        TimelineAction::SwitchBranch { name } => family.switch_branch(name).map_err(patch)?,
        TimelineAction::DeleteBranch { name } => family.delete_branch(name).map_err(patch)?,
        TimelineAction::MergeBranch { name } => {
            if let Err(conflicts) = family.merge_branch(name).map_err(patch)? {
                let mut error = failure(
                    "conflict",
                    format!(
                        "branch '{name}' and the active branch define {} differently",
                        conflicts
                            .iter()
                            .map(|c| format!("'{}'", c.feature))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
                error.details = json!({"branch_conflicts": conflicts});
                return Err(error);
            }
        }
    }
    Ok((family.features.clone(), family.history.clone()) != before)
}
