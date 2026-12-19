//! Candidate placements and mate checks for guarded assembly edits.
use super::*;

const MAX_FREE_INSTANCES: usize = 128;
const MAX_REPORTED_CHECKS: usize = 64;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Solve {
    #[schemars(length(min = 1, max = MAX_FREE_INSTANCES))]
    free: Vec<FreeInstance>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct FreeInstance {
    instance: String,
    expected: Placement,
}

impl Solve {
    pub(super) fn guard(&self, original: &ModelDocument) -> Result<(), Failure> {
        if !(1..=MAX_FREE_INSTANCES).contains(&self.free.len()) {
            return Err(failure("request", "select 1..128 free instances to solve"));
        }
        let mut seen = HashSet::new();
        for entry in &self.free {
            if !seen.insert(&entry.instance) {
                return Err(failure(
                    "request",
                    format!("duplicate free instance '{}'", entry.instance),
                ));
            }
            guard_placement(&original.instances, &entry.instance, entry.expected)?;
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
        candidate.assembly.relationships = candidate
            .assembly
            .relationships
            .iter()
            .filter(|mate| applicable(&candidate, mate))
            .cloned()
            .collect();
        let solved = match candidate
            .solve_placements_with(&free, &mut |graph, endpoint| datums.local(graph, endpoint))
        {
            Ok(solved) => solved,
            Err(error) => {
                return Ok(
                    json!({"solved": false, "error": {"status": datum_status(&error), "message": error.message}, "placements": []}),
                );
            }
        };
        let mut placements = Vec::new();
        if solved.solved {
            for id in free {
                let placement = candidate.node(id).expect("solved instance").placement();
                graph
                    .set_placement(id, placement)
                    .map_err(|error| model_failure("placement_solve", error))?;
                placements.push(json!({"instance": id, "placement": placement}));
            }
        }
        let mut checks = solved.checks;
        let check_count = checks.len();
        checks.sort_by_key(|check| check.satisfied);
        checks.truncate(MAX_REPORTED_CHECKS);
        Ok(
            json!({"solved": solved.solved, "iterations": solved.iterations,
            "max_residual": solved.max_residual, "free_degrees": solved.free_degrees,
                "redundant_equations": solved.redundant_equations, "checks": checks,
                "check_count": check_count,
            "placements": placements}),
        )
    }
}

fn guard_placement(
    instances: &[InstanceNode],
    id: &str,
    expected: Placement,
) -> Result<(), Failure> {
    match instances.iter().find(|node| node.id() == id) {
        Some(node) if node.placement() == expected => Ok(()),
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
        guard_placement(&model.instances, instance, **expected)?;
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
) -> HashSet<String> {
    let mut moved: HashSet<_> = solve
        .into_iter()
        .flat_map(|solve| solve.free.iter().map(|entry| entry.instance.as_str()))
        .collect();
    let mut ids = HashSet::new();
    for change in changes {
        match change {
            Change::ReplacePlacement { instance, .. } => {
                moved.insert(instance);
            }
            Change::AddRelationship { relationship }
            | Change::ReplaceRelationship { relationship, .. } => {
                ids.insert(relationship.id.clone());
            }
            _ => {}
        }
    }
    ids.extend(
        graph
            .assembly
            .relationships
            .iter()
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
        .relationships
        .iter()
        .filter(|mate| ids.contains(&mate.id))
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
    let count = rows.len();
    if count > MAX_REPORTED_CHECKS {
        rows.sort_by_key(|row| matches!(row["status"].as_str(), Some("passed" | "suppressed")));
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
        .map(|solve| solve.evaluate(graph, &session, &mut datums))
        .transpose()?;
    Ok(Results {
        solved,
        mates: check(graph, ids, &mut datums, &session, repair_source),
    })
}
