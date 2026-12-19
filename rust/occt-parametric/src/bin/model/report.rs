use occt_parametric::*;
use serde_json::{Value, json};

pub fn feature_states(document: &ModelDocument) -> Value {
    json!(
        std::iter::once(&document.family)
            .chain(&document.additional_families)
            .map(|family| {
                let history = &family.history;
                let mut value = json!({"family": family.id, "head": history.head,
                "features": family.history_states().expect("validated history").into_iter()
                    .map(|(id, state)| { let mut value = serde_json::to_value(state).expect("feature state");
                        value["feature"] = json!(id); value }).collect::<Vec<_>>() });
                // Branches and bookmarks (schema 185), when the family has any.
                if history.branch.is_some() || !history.branches.is_empty() {
                    value["branch"] = json!(history.branch_name());
                    value["branches"] =
                        json!(history.branches.iter().map(|b| &b.name).collect::<Vec<_>>());
                }
                if !history.bookmarks.is_empty() {
                    value["bookmarks"] =
                        json!(history.bookmarks.iter().map(|b| &b.name).collect::<Vec<_>>());
                }
                value
            })
            .collect::<Vec<_>>()
    )
}

pub fn diagnostics(items: &[FeatureDiagnostic]) -> Value {
    json!(
        items
            .iter()
            .map(
                |d| json!({"feature":d.feature,"kind":format!("{:?}",d.kind),
        "code":d.code,"name":d.name,"selection":d.selection,"selector":d.selector,"input":d.input})
            )
            .collect::<Vec<_>>()
    )
}
pub(super) fn result(scope: &str, result: &VerificationResult) -> Value {
    super::view_data::verification_result(scope, result)
}
pub fn verification(generation: &GraphRegeneration<'_>) -> Value {
    let mut instances = generation.instances().collect::<Vec<_>>();
    instances.sort_by_key(|(id, _)| *id);
    let mut results = Vec::new();
    for (id, generated) in instances {
        results.extend(generated.verification.iter().map(|r| result(id, r)));
    }
    results.extend(
        generation
            .verification()
            .iter()
            .map(|r| result("assembly", r)),
    );
    json!(results)
}

/// Most verification rows and outputs in a rejected build's report; failures
/// come first. The report is one stderr line, so it stays well under the
/// MCP server's 1 MiB read.
pub const MAX_REJECTED_ROWS: usize = 500;

/// `scope/requirement` labels of failed required requirements, in table
/// order. Assembly rows use the assembly's requirements, others the family's.
pub fn required_failures(
    graph: &InstanceGraph<'_>,
    generation: &GraphRegeneration<'_>,
) -> Result<Vec<String>, ModelError> {
    fn append(
        failed: &mut Vec<String>,
        scope: &str,
        results: &[VerificationResult],
        required: impl Fn(&str) -> bool,
    ) {
        for result in results {
            if result.status != VerificationStatus::Passed && required(&result.requirement_id) {
                failed.push(format!("{scope}/{}", result.requirement_id));
            }
        }
    }

    let mut failed = Vec::new();
    let mut instances: Vec<_> = generation.instances().collect();
    instances.sort_unstable_by_key(|(id, _)| *id);
    for (id, generated) in instances {
        if generated.verification.is_empty() {
            continue;
        }
        let part = graph.resolve(id)?;
        append(&mut failed, id, &generated.verification, |id| {
            part.definition
                .requirements
                .iter()
                .any(|r| r.id == id && r.priority == RequirementPriority::Required)
        });
    }
    append(&mut failed, "assembly", generation.verification(), |id| {
        graph
            .assembly
            .requirements
            .iter()
            .any(|r| r.id == id && r.priority == RequirementPriority::Required)
    });
    Ok(failed)
}

/// Report fields for a build rejected by required requirements: the whole
/// verification table with measurements and witnesses, every selected
/// output's measurements, and the failing labels, each capped at
/// `MAX_REJECTED_ROWS` with counts of what was left out.
pub fn rejected(
    document: &ModelDocument,
    generation: &GraphRegeneration<'_>,
    verification: Value,
    outputs: Vec<Value>,
    failed: Vec<String>,
) -> Value {
    let rows = verification.as_array().cloned().unwrap_or_default();
    let total = rows.len();
    let passed = rows.iter().filter(|r| r["status"] == "passed").count();
    let (mut kept, rest): (Vec<_>, Vec<_>) =
        rows.into_iter().partition(|r| r["status"] != "passed");
    kept.extend(rest);
    kept.truncate(MAX_REJECTED_ROWS);
    let output_total = outputs.len();
    let failed_total = failed.len();
    json!({
        "accepted": false,
        "feature_states": feature_states(document),
        "generated_variants": generation.generated_variants(),
        "required_failures": failed.into_iter().take(MAX_REJECTED_ROWS).collect::<Vec<_>>(),
        "verification": kept,
        "verification_counts": {
            "total": total,
            "passed": passed,
            "failed": total - passed,
            "required_failed": failed_total,
            "omitted": total - total.min(MAX_REJECTED_ROWS),
        },
        "outputs": outputs.into_iter().take(MAX_REJECTED_ROWS).collect::<Vec<_>>(),
        "outputs_omitted": output_total - output_total.min(MAX_REJECTED_ROWS),
    })
}

/// `required verification failed: a, b, ...` naming at most ten failures.
pub fn failure_message(failed: &[String]) -> String {
    let named = failed
        .iter()
        .take(10)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match failed.len() {
        0..=10 => format!("required verification failed: {named}"),
        n => format!("required verification failed: {named} and {} more", n - 10),
    }
}

/// The fastened joints an output is built from (schema 186): each joint's
/// screw, how it fits, and its parts list. Empty when it uses none.
/// O(features + joints · positions · stack ray casts).
pub fn fastened_joints(
    session: &occt_bridge::Session,
    graph: &InstanceGraph<'_>,
    generation: &GraphRegeneration<'_>,
    output: &InstanceOutputRef,
) -> Result<Vec<Value>, ModelError> {
    let resolved = graph.resolve_with_placement(&output.instance)?;
    let features = &resolved.instance.definition.features;
    // Joints upstream of the output feature, or the output itself.
    let by_id: std::collections::HashMap<&str, &FeatureDefinition> =
        features.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut pending = vec![output.output.as_str()];
    let mut used = std::collections::HashSet::new();
    while let Some(id) = pending.pop() {
        let Some(feature) = by_id.get(id) else {
            continue;
        };
        if !seen.insert(id) {
            continue;
        }
        if matches!(
            feature.operation,
            FeatureOperation::FastenedJoint(FastenedJointOperation { .. })
        ) {
            used.insert(id);
        }
        pending.extend(feature.operation.dependencies());
    }
    if used.is_empty() {
        return Ok(Vec::new());
    }
    let result = generation
        .result(&output.instance)
        .ok_or_else(|| ModelError::new(format!("unknown instance '{}'", output.instance)))?;
    let placements: Vec<Placement> = std::iter::once(resolved.placement)
        .chain(resolved.frames.iter().copied())
        .collect();
    let joints = resolved
        .instance
        .fastened_joints(session, result, &placements)?;
    Ok(joints
        .into_iter()
        .filter(|(id, _)| used.contains(id.as_str()))
        .map(|(id, placed)| placed.plan.report(&id, &placed.stack))
        .collect())
}
