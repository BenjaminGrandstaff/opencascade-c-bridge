//! Candidate placements and mate checks for guarded assembly edits.
use super::*;

const MAX_FREE_INSTANCES: usize = 128;
const MAX_REPORTED_CHECKS: usize = 64;
const MAX_TOTAL_FREE_INSTANCES: usize = 256;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Solve {
    #[schemars(length(min = 1, max = MAX_FREE_INSTANCES))]
    free: Vec<FreeInstance>,
    #[serde(default)]
    scope: PlacementScope,
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
enum PlacementScope {
    #[default]
    Shared,
    Configuration,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct FreeInstance {
    instance: String,
    expected: Placement,
}

struct SolvePlan<'a> {
    free: &'a [FreeInstance],
    scope: PlacementScope,
}

impl Solve {
    pub(super) fn guard(
        &self,
        original: &ModelDocument,
        configuration: Option<&str>,
    ) -> Result<(), Failure> {
        self.plan().guard(original, configuration)
    }

    fn plan(&self) -> SolvePlan<'_> {
        SolvePlan {
            free: &self.free,
            scope: self.scope,
        }
    }
}

impl SolvePlan<'_> {
    fn guard(&self, original: &ModelDocument, configuration: Option<&str>) -> Result<(), Failure> {
        if !(1..=MAX_FREE_INSTANCES).contains(&self.free.len()) {
            return Err(failure("request", "select 1..128 free instances to solve"));
        }
        let overrides = if self.scope == PlacementScope::Configuration {
            let id = configuration.ok_or_else(|| {
                failure(
                    "request",
                    "configuration-scoped placement solve requires a named configuration",
                )
            })?;
            original
                .assembly
                .configurations
                .iter()
                .find(|entry| entry.id == id)
                .map(|entry| &entry.placements)
        } else {
            None
        };
        let mut seen = HashSet::new();
        for entry in self.free {
            if !seen.insert(&entry.instance) {
                return Err(failure(
                    "request",
                    format!("duplicate free instance '{}'", entry.instance),
                ));
            }
            guard_placement(
                &original.instances,
                &entry.instance,
                entry.expected,
                overrides
                    .and_then(|entries| entries.get(&entry.instance))
                    .copied(),
            )?;
        }
        Ok(())
    }

    fn evaluate(
        &self,
        graph: &mut InstanceGraph<'_>,
        session: &Session,
        datums: &mut AssemblyDatums<'_>,
    ) -> Result<Value, Failure> {
        let free: Vec<_> = self
            .free
            .iter()
            .map(|entry| entry.instance.as_str())
            .collect();
        let mut candidate = graph.clone();
        if candidate
            .patterns()
            .iter()
            .any(|pattern| pattern.count_driver.is_some() || pattern.span_driver.is_some())
        {
            candidate
                .refresh_driven_patterns(session)
                .map_err(|error| model_failure("placement_solve", error))?;
        }
        if let Some(id) = free.iter().find(|id| candidate.is_suppressed(id)) {
            return Err(failure(
                "placement_solve",
                format!("free instance '{id}' is suppressed"),
            ));
        }
        let configuration = if self.scope == PlacementScope::Configuration {
            let id = candidate
                .active_configuration()
                .expect("guarded named configuration")
                .to_owned();
            for instance in &free {
                let placement = candidate
                    .effective_placement(instance)
                    .map_err(|error| model_failure("placement_solve", error))?;
                candidate
                    .set_configuration_placement(&id, instance, placement)
                    .map_err(|error| model_failure("placement_solve", error))?;
            }
            Some(id)
        } else {
            if let Some(id) = free
                .iter()
                .find(|id| candidate.assembly.configured_placement(id).is_some())
            {
                return Err(failure(
                    "placement_solve",
                    format!(
                        "instance '{id}' has a configuration placement; use configuration scope"
                    ),
                ));
            }
            None
        };
        let solved = match candidate
            .solve_placements_with(&free, &mut |graph, endpoint| datums.local(graph, endpoint))
        {
            Ok(solved) => solved,
            Err(error) => {
                return Ok(
                    json!({"solved": false, "scope": self.scope, "configuration": configuration, "error": {"status": datum_status(&error), "message": error.message}, "placements": []}),
                );
            }
        };
        let mut placements = Vec::new();
        if solved.solved {
            for id in free {
                let placement = candidate
                    .effective_placement(id)
                    .map_err(|error| model_failure("placement_solve", error))?;
                let result = match &configuration {
                    Some(configuration) => {
                        graph.set_configuration_placement(configuration, id, placement)
                    }
                    None => graph.set_placement(id, placement),
                };
                result.map_err(|error| model_failure("placement_solve", error))?;
                placements.push(json!({"instance": id, "placement": placement}));
            }
        }
        let mut checks = solved.checks;
        let check_count = checks.len();
        checks.sort_by_key(|check| check.satisfied);
        checks.truncate(MAX_REPORTED_CHECKS);
        Ok(
            json!({"solved": solved.solved, "scope": self.scope, "configuration": configuration, "iterations": solved.iterations,
            "max_residual": solved.max_residual, "free_degrees": solved.free_degrees,
                "redundant_equations": solved.redundant_equations, "checks": checks,
                "check_count": check_count,
            "placements": placements}),
        )
    }
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub(super) struct ConfigurationSolves(
    #[schemars(length(min = 1, max = configurations::MAX_CONFIGURATIONS))] Vec<ConfigurationSolve>,
);

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConfigurationSolve {
    configuration: String,
    #[schemars(length(min = 1, max = MAX_FREE_INSTANCES))]
    free: Vec<FreeInstance>,
}

impl ConfigurationSolve {
    fn plan(&self) -> SolvePlan<'_> {
        SolvePlan {
            free: &self.free,
            scope: PlacementScope::Configuration,
        }
    }
}

impl ConfigurationSolves {
    pub(super) fn configurations(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|solve| solve.configuration.as_str())
    }

    pub(super) fn guard(&self, original: &ModelDocument) -> Result<(), Failure> {
        if !(1..=configurations::MAX_CONFIGURATIONS).contains(&self.0.len()) {
            return Err(failure("request", "select 1..16 configurations to solve"));
        }
        if self.0.iter().map(|solve| solve.free.len()).sum::<usize>() > MAX_TOTAL_FREE_INSTANCES {
            return Err(failure(
                "request",
                "select at most 256 free instances across the configuration solves",
            ));
        }
        let mut seen = HashSet::new();
        for solve in &self.0 {
            let id = &solve.configuration;
            if !seen.insert(id) {
                return Err(failure(
                    "request",
                    format!("duplicate solve for configuration '{id}'"),
                ));
            }
            solve
                .plan()
                .guard(original, Some(id))
                .map_err(|mut error| {
                    error.message = format!("configuration '{id}': {}", error.message);
                    error
                })?;
        }
        Ok(())
    }

    pub(super) fn evaluate(
        &self,
        graph: &mut InstanceGraph<'_>,
    ) -> Result<ConfigurationSolveResults, Failure> {
        let mut rows = Vec::with_capacity(self.0.len());
        let mut passed = true;
        for solve in &self.0 {
            let id = &solve.configuration;
            let mut candidate = graph.clone();
            candidate
                .set_active_configuration(Some(id))
                .map_err(|e| model_failure("request", e))?;
            let session = Session::new().map_err(|e| failure("kernel", e))?;
            let row = match solve.plan().evaluate(
                &mut candidate,
                &session,
                &mut AssemblyDatums::new(&session),
            ) {
                Ok(row) => row,
                Err(error) => json!({"solved":false, "scope":"configuration", "configuration": id,
                    "error":{"stage":error.stage,"message":error.message,"diagnostics":error.diagnostics}, "placements": []}),
            };
            let solved = row["solved"] == true;
            if solved {
                graph
                    .configuration_mut(id)
                    .map_err(|e| model_failure("request", e))?
                    .placements = candidate
                    .configuration_mut(id)
                    .map_err(|e| model_failure("request", e))?
                    .placements
                    .clone();
            }
            passed &= solved;
            rows.push(row);
        }
        Ok(ConfigurationSolveResults { rows, passed })
    }
}

pub(super) struct ConfigurationSolveResults {
    rows: Vec<Value>,
    pub(super) passed: bool,
}

impl ConfigurationSolveResults {
    pub(super) fn attach(&self, report: &mut Value) {
        report["configuration_placement_solves"] = json!(self.rows);
        report["configuration_placement_solves_passed"] = json!(self.passed);
    }
}

fn guard_placement(
    instances: &[InstanceNode],
    id: &str,
    expected: Placement,
    configured: Option<Placement>,
) -> Result<(), Failure> {
    match instances.iter().find(|node| node.id() == id) {
        Some(node) if configured.unwrap_or_else(|| node.placement()) == expected => Ok(()),
        Some(_) => Err(failure(
            "conflict",
            format!("placement of instance '{id}' differs from expected snapshot"),
        )),
        None => Err(failure(
            "conflict",
            format!("expected instance '{id}' is missing"),
        )),
    }
}

pub(super) fn apply_placements(
    model: &mut ModelDocument,
    changes: &[&Change],
) -> Result<(), Failure> {
    if changes.is_empty() {
        return Ok(());
    }
    let mut graph = model
        .instance_graph()
        .map_err(|error| model_failure("validation", error))?;
    for change in changes {
        let Change::ReplacePlacement {
            instance,
            expected,
            placement,
        } = change
        else {
            unreachable!("dispatched placement edit");
        };
        guard_placement(&model.instances, instance, **expected, None)?;
        graph
            .set_placement(instance, **placement)
            .map_err(|error| model_failure("patch", error))?;
    }
    let refreshed = ModelDocument::from_graph(&graph);
    model.instances = refreshed.instances;
    model.patterns = refreshed.patterns;
    Ok(())
}

pub(super) fn apply_relationship(
    relationships: &mut Vec<AssemblyRelationship>,
    id: &str,
    change: &Change,
) -> Result<(), Failure> {
    let (expected, replacement) = match change {
        Change::AddRelationship { relationship } => (None, Some(relationship.as_ref())),
        Change::ReplaceRelationship {
            expected,
            relationship,
        } => {
            if expected.id != relationship.id {
                return Err(failure(
                    "patch",
                    "replacement must preserve the relationship ID",
                ));
            }
            (Some(expected.as_ref()), Some(relationship.as_ref()))
        }
        Change::RemoveRelationship { expected } => (Some(expected.as_ref()), None),
        _ => unreachable!("dispatched relationship edit"),
    };
    super::apply_guarded_entity(
        relationships,
        "relationship",
        id,
        |mate| &mate.id,
        expected,
        replacement,
    )
}

pub(super) fn affected_relationships(
    graph: &InstanceGraph<'_>,
    changes: &[Change],
    solve: Option<&Solve>,
    batch: Option<&ConfigurationSolves>,
) -> HashSet<String> {
    let mut moved: HashSet<_> = solve
        .into_iter()
        .flat_map(|solve| solve.free.iter().map(|entry| entry.instance.as_str()))
        .chain(
            batch
                .into_iter()
                .flat_map(|batch| batch.0.iter())
                .flat_map(|solve| solve.free.iter().map(|entry| entry.instance.as_str())),
        )
        .collect();
    let mut ids = HashSet::new();
    for change in changes {
        match change {
            Change::ReplacePlacement { instance, .. }
            | Change::ReplaceComponent { instance, .. } => {
                moved.insert(instance);
            }
            Change::AddRelationship { relationship }
            | Change::ReplaceRelationship { relationship, .. } => {
                ids.insert(relationship.id.clone());
            }
            Change::AddConfiguration { configuration } => {
                moved.extend(configuration.placements.keys().map(String::as_str));
                ids.extend(configuration.relationships.keys().cloned());
            }
            Change::ReplaceConfiguration {
                expected,
                configuration,
            } => {
                moved.extend(
                    expected
                        .placements
                        .keys()
                        .chain(configuration.placements.keys())
                        .map(String::as_str),
                );
                ids.extend(
                    expected
                        .relationships
                        .keys()
                        .chain(configuration.relationships.keys())
                        .cloned(),
                );
            }
            _ => {}
        }
    }
    ids.extend(
        graph
            .assembly
            .relationships
            .iter()
            .chain(
                graph
                    .assembly
                    .configurations
                    .iter()
                    .flat_map(|entry| entry.relationships.values().flatten()),
            )
            .filter(|mate| {
                moved.contains(mate.first.instance.as_str())
                    || moved.contains(mate.second.instance.as_str())
                    || [&mate.first, &mate.second].into_iter().any(|endpoint| {
                        graph.resolve(&endpoint.instance).is_ok_and(|part| {
                            AssemblyDatums::requires_geometry(part.definition, &endpoint.datum)
                        })
                    })
            })
            .map(|mate| mate.id.clone()),
    );
    ids
}

fn applicable(graph: &InstanceGraph<'_>, mate: &AssemblyRelationship) -> bool {
    !graph.is_suppressed(&mate.first.instance) && !graph.is_suppressed(&mate.second.instance)
}

pub(super) struct Mates {
    rows: Vec<Value>,
    count: usize,
    pub(super) passed: bool,
}

impl Mates {
    pub(super) fn attach(&self, value: &mut Value) {
        if !self.rows.is_empty() {
            value["relationship_checks"] = json!(self.rows);
            value["relationship_checks_passed"] = json!(self.passed);
            value["relationship_check_count"] = json!(self.count);
        }
    }
}

fn datum_status(error: &ModelError) -> &'static str {
    match error.selection_issue {
        Some(SelectionIssue::Missing) => "missing",
        Some(SelectionIssue::Ambiguous) => "ambiguous",
        None => "unavailable",
    }
}

pub(super) fn check(
    graph: &InstanceGraph<'_>,
    ids: &HashSet<String>,
    datums: &mut AssemblyDatums<'_>,
    session: &Session,
    repair_source: Option<&ModelDocument>,
) -> Mates {
    let mut rows = Vec::new();
    let mut passed = true;
    let mut guidance = None;
    for mate in graph
        .assembly
        .effective_relationships()
        .into_iter()
        .filter(|mate| {
            ids.contains(&mate.id) || graph.assembly.configured_relationship(&mate.id).is_some()
        })
    {
        let row = if applicable(graph, mate) {
            match datums.check(graph, mate) {
                Ok(check) => {
                    passed &= check.satisfied;
                    json!({"id": mate.id, "status": if check.satisfied {"passed"} else {"failed"},
                        "linear_residual_mm": check.linear_residual, "angular_residual_rad": check.angular_residual})
                }
                Err(error) => {
                    passed = false;
                    let mut row = json!({"id": mate.id, "status": datum_status(&error), "message": error.message});
                    if let Some(original) = repair_source {
                        let guidance = guidance.get_or_insert_with(|| {
                            mate_repair::Guidance::new(original, graph, session)
                        });
                        let repairs = guidance.for_mate(graph, mate, datums);
                        if !repairs.is_empty() {
                            row["repair_options"] = json!(repairs);
                        }
                    }
                    row
                }
            }
        } else {
            json!({"id": mate.id, "status": "suppressed"})
        };
        rows.push(row);
    }
    for mate in &graph.assembly.relationships {
        if graph.assembly.relationship_disabled(&mate.id) {
            rows.push(json!({"id": mate.id, "status": "disabled"}));
        }
    }
    let count = rows.len();
    if count > MAX_REPORTED_CHECKS {
        rows.sort_by_key(|row| {
            matches!(
                row["status"].as_str(),
                Some("passed" | "suppressed" | "disabled")
            )
        });
        rows.truncate(MAX_REPORTED_CHECKS);
    }
    Mates {
        rows,
        count,
        passed,
    }
}

pub(super) struct Results {
    solved: Option<Value>,
    mates: Mates,
}

impl Results {
    pub(super) fn attach(&self, value: &mut Value) {
        if let Some(solved) = &self.solved {
            value["placement_solve"] = solved.clone();
        }
        self.mates.attach(value);
    }

    pub(super) fn passed(&self) -> bool {
        self.solved
            .as_ref()
            .is_none_or(|solve| solve["solved"] == true)
            && self.mates.passed
    }

    pub(super) fn rejection(&self) -> Option<Failure> {
        if self
            .solved
            .as_ref()
            .is_some_and(|solve| solve["solved"] == false)
        {
            Some(failure(
                "placement_solve",
                "the free instances could not satisfy their relationships",
            ))
        } else if !self.mates.passed {
            Some(failure(
                "relationships",
                "one or more affected assembly relationships failed",
            ))
        } else {
            None
        }
    }
}

pub(super) fn evaluate(
    graph: &mut InstanceGraph<'_>,
    solve: Option<&Solve>,
    ids: &HashSet<String>,
    repair_source: Option<&ModelDocument>,
) -> Result<Results, Failure> {
    let session = Session::new().map_err(|error| failure("kernel", error))?;
    let mut datums = AssemblyDatums::new(&session);
    let solved = solve
        .map(|solve| solve.plan().evaluate(graph, &session, &mut datums))
        .transpose()?;
    Ok(Results {
        solved,
        mates: check(graph, ids, &mut datums, &session, repair_source),
    })
}
