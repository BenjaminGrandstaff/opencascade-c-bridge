//! Verify named configurations of a candidate without changing its active one.
use super::*;

pub(super) const MAX_CONFIGURATIONS: usize = 16;
const MAX_ROWS: usize = 32;

pub(super) fn apply(
    configurations: &mut Vec<Configuration>,
    id: &str,
    change: &Change,
) -> Result<(), Failure> {
    let (expected, replacement) = match change {
        Change::AddConfiguration { configuration } => (None, Some(configuration.as_ref())),
        Change::ReplaceConfiguration {
            expected,
            configuration,
        } => {
            if expected.id != configuration.id {
                return Err(failure(
                    "patch",
                    "replacement must preserve the configuration ID",
                ));
            }
            (Some(expected.as_ref()), Some(configuration.as_ref()))
        }
        Change::RemoveConfiguration { expected } => (Some(expected.as_ref()), None),
        _ => unreachable!("dispatched configuration edit"),
    };
    super::apply_guarded_entity(
        configurations,
        "configuration",
        id,
        |entry| &entry.id,
        expected,
        replacement,
    )
}

#[derive(Default, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ConfigurationChecks {
    #[schemars(length(min = 1, max = MAX_CONFIGURATIONS))]
    configurations: Vec<String>,
    /// Drawing with a parts list to include in each configuration report.
    bom_drawing: Option<String>,
}

pub(super) struct Results {
    rows: Vec<Value>,
    pub(super) passed: bool,
}

impl Results {
    pub(super) fn attach(&self, report: &mut Value) {
        report["configuration_checks"] = json!(self.rows);
        report["configuration_checks_passed"] = json!(self.passed);
    }
}

impl ConfigurationChecks {
    pub(super) fn with_solves(
        selection: Option<Self>,
        solves: &assembly_edits::ConfigurationSolves,
    ) -> Result<Self, Failure> {
        Self::including(selection, solves.configurations())
    }

    pub(super) fn including<'a>(
        selection: Option<Self>,
        configurations: impl Iterator<Item = &'a str>,
    ) -> Result<Self, Failure> {
        if selection
            .as_ref()
            .is_some_and(|checks| checks.configurations.is_empty())
        {
            return Err(failure("request", "select 1..16 configurations to check"));
        }
        let mut selection = selection.unwrap_or_default();
        for id in configurations {
            if !selection
                .configurations
                .iter()
                .any(|existing| existing == id)
            {
                selection.configurations.push(id.to_owned());
            }
        }
        if selection.configurations.len() > MAX_CONFIGURATIONS {
            return Err(failure(
                "request",
                "an edit can verify at most 16 configurations",
            ));
        }
        Ok(selection)
    }

    pub(super) fn evaluate(
        &self,
        document: &ModelDocument,
        graph: &InstanceGraph<'_>,
        checks: &[references::ReferenceCheck],
        mates: &HashSet<String>,
        repair_source: Option<&ModelDocument>,
        replacements: Option<&components::Replacements<'_>>,
    ) -> Result<Results, Failure> {
        if !(1..=MAX_CONFIGURATIONS).contains(&self.configurations.len()) {
            return Err(failure("request", "select 1..16 configurations to check"));
        }
        if self.configurations.len() * checks.len() > references::MAX_CHECKS {
            return Err(failure(
                "request",
                "at most 256 reference checks across the selected configurations are supported",
            ));
        }
        let mut seen = HashSet::new();
        for id in &self.configurations {
            if !seen.insert(id) {
                return Err(failure(
                    "request",
                    format!("duplicate configuration '{id}'"),
                ));
            }
            if !document
                .assembly
                .configurations
                .iter()
                .any(|configuration| &configuration.id == id)
            {
                return Err(failure("request", format!("unknown configuration '{id}'")));
            }
        }
        let drawing = self
            .bom_drawing
            .as_ref()
            .map(|id| {
                document
                    .drawings
                    .iter()
                    .find(|drawing| &drawing.id == id && drawing.parts_list.is_some())
                    .ok_or_else(|| {
                        failure("request", format!("drawing '{id}' must have a parts list"))
                    })
            })
            .transpose()?;

        let mut rows = Vec::with_capacity(self.configurations.len());
        let mut passed = true;
        for id in &self.configurations {
            let mut configured = graph.clone();
            configured
                .set_active_configuration(Some(id))
                .map_err(|e| model_failure("configuration", e))?;
            let session = Session::new().map_err(|e| failure("kernel", e))?;
            let mut row = json!({"configuration": id});
            // Regeneration refreshes driven patterns before reference checks.
            let verification = verify(&mut configured, &session, drawing, replacements, &mut row);
            let references = references::evaluate(&configured, checks)?;
            references.attach(&mut row);
            let mates = assembly_edits::check(
                &configured,
                mates,
                &mut AssemblyDatums::new(&session),
                &session,
                repair_source,
            );
            mates.attach(&mut row);
            let verified = match verification {
                Ok(verified) => verified,
                Err(error) => {
                    row["error"] = json!({"stage": error.stage, "message": error.message, "diagnostics": error.diagnostics});
                    false
                }
            };
            let passed_row = verified && references.passed && mates.passed;
            row["status"] = json!(if passed_row { "passed" } else { "failed" });
            passed &= passed_row;
            rows.push(row);
        }
        Ok(Results { rows, passed })
    }
}

fn verify(
    graph: &mut InstanceGraph<'_>,
    session: &Session,
    drawing: Option<&DrawingDefinition>,
    replacements: Option<&components::Replacements<'_>>,
    row: &mut Value,
) -> Result<bool, Failure> {
    let generation = graph
        .regenerate_all_reporting(session)
        .map_err(|e| model_failure("regeneration", e))?;
    let failed = report::required_failures(graph, &generation)
        .map_err(|e| model_failure("verification", e))?;
    let mut verification = report::verification(&generation);
    let verification = verification.as_array_mut().expect("verification table");
    // Keep failing measurements ahead of passing rows when the table is capped.
    verification.sort_by_key(|result| result["status"] == "passed");
    row["verification_count"] = json!(verification.len());
    row["verification"] = json!(&verification[..verification.len().min(MAX_ROWS)]);
    row["required_failure_count"] = json!(failed.len());
    row["required_failures"] = json!(&failed[..failed.len().min(MAX_ROWS)]);
    if let Some(drawing) = drawing {
        let parts = drawing
            .parts_list_items(graph)
            .map_err(|e| model_failure("parts_list", e))?;
        row["bom"] = json!({"drawing": drawing.id, "item_count": parts.len(), "items": &parts[..parts.len().min(MAX_ROWS)]});
        if let Some(replacements) = replacements {
            row["bom_changes"] = replacements.bom_changes(drawing, graph, session, &parts)?;
        }
    }
    Ok(failed.is_empty())
}
