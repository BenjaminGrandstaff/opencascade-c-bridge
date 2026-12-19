//! Check declared interfaces against candidate geometry, including the
//! successfully built prefix of a part whose downstream features failed.
use super::*;
use occt_bridge::Vec3;
use serde::Serialize;
use std::{cmp::Ordering, collections::BTreeMap};

pub(super) const MAX_CHECKS: usize = 256;

#[derive(Deserialize, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum ReferenceCheck {
    Named {
        instance: String,
        output: String,
        name: String,
        /// Intentional multi-face or multi-edge references can specify a count.
        #[serde(default = "one")]
        #[schemars(range(min = 1))]
        expected_count: usize,
    },
    Datum {
        instance: String,
        name: String,
    },
}

fn one() -> usize {
    1
}

impl ReferenceCheck {
    fn instance(&self) -> &str {
        match self {
            Self::Named { instance, .. } | Self::Datum { instance, .. } => instance,
        }
    }
}

pub(super) struct Checks<'a> {
    rows: Vec<Row<'a>>,
    pub(super) passed: bool,
}

impl Checks<'_> {
    pub(super) fn attach(&self, report: &mut Value) {
        if !self.rows.is_empty() {
            report["reference_checks"] = json!(self.rows);
            report["reference_checks_passed"] = json!(self.passed);
        }
    }

    pub(super) fn rejection(&self) -> Failure {
        self.attach_failure(failure(
            "references",
            "required references need repair before applying the edit",
        ))
    }

    pub(super) fn attach_failure(&self, mut error: Failure) -> Failure {
        if !self.rows.is_empty() {
            if error.details.is_null() {
                error.details = json!({});
            }
            self.attach(&mut error.details);
        }
        error
    }
}

#[derive(Serialize)]
struct Row<'a> {
    #[serde(flatten)]
    check: &'a ReferenceCheck,
    #[serde(flatten)]
    result: Outcome,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Outcome {
    Resolved {
        #[serde(skip_serializing_if = "Option::is_none")]
        matched: Option<usize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        geometry: Option<Value>,
    },
    Missing {
        message: String,
    },
    Ambiguous {
        message: String,
    },
    Unavailable {
        message: String,
    },
}

impl From<ModelError> for Outcome {
    fn from(error: ModelError) -> Self {
        let message = error.message;
        match error.selection_issue {
            Some(SelectionIssue::Missing) => Self::Missing { message },
            Some(SelectionIssue::Ambiguous) => Self::Ambiguous { message },
            None => Self::Unavailable { message },
        }
    }
}

pub(super) fn evaluate<'a>(
    graph: &InstanceGraph<'_>,
    checks: &'a [ReferenceCheck],
) -> Result<Checks<'a>, Failure> {
    if checks.is_empty() {
        return Ok(Checks {
            rows: vec![],
            passed: true,
        });
    }
    let mut by_instance = BTreeMap::<_, Vec<_>>::new();
    for (index, check) in checks.iter().enumerate() {
        if matches!(
            check,
            ReferenceCheck::Named {
                expected_count: 0,
                ..
            }
        ) {
            return Err(failure(
                "request",
                "reference check expected_count must be positive",
            ));
        }
        by_instance
            .entry(check.instance())
            .or_default()
            .push((index, check));
    }
    let session = Session::new().map_err(|error| failure("kernel", error))?;
    let mut rows = Vec::with_capacity(checks.len());
    for (instance, selected) in by_instance {
        let result = graph.resolve(instance).and_then(|part| {
            if graph.is_suppressed(instance) {
                return Err(ModelError::new(format!(
                    "instance '{instance}' is suppressed"
                )));
            }
            let (generated, error) = partial_geometry(&part, &session)?;
            Ok((part, generated, error))
        });
        let mut planes = None;
        for (index, check) in selected {
            let result = match &result {
                Err(error) => error.clone().into(),
                Ok((part, generated, error)) => match check {
                    ReferenceCheck::Named {
                        output,
                        name,
                        expected_count,
                        ..
                    } => named(
                        &session,
                        part,
                        generated,
                        error.as_ref(),
                        output,
                        name,
                        *expected_count,
                    ),
                    ReferenceCheck::Datum { name, .. } => {
                        datum(&session, part, generated, name, &mut planes)
                    }
                },
            };
            rows.push((index, Row { check, result }));
        }
    }
    rows.sort_unstable_by_key(|(index, _)| *index);
    let rows: Vec<_> = rows.into_iter().map(|(_, row)| row).collect();
    let passed = rows
        .iter()
        .all(|row| matches!(row.result, Outcome::Resolved { .. }));
    Ok(Checks { rows, passed })
}

fn named(
    session: &Session,
    part: &PartInstance<'_>,
    generated: &GeneratedResult<'_>,
    generation_error: Option<&ModelError>,
    output: &str,
    name: &str,
    expected: usize,
) -> Outcome {
    let Some(reference) = part.definition.references.iter().find(|r| r.name == name) else {
        return Outcome::Missing {
            message: format!("unknown named reference '{name}'"),
        };
    };
    if generated.shape(output).is_none() {
        let reason = generation_error.map_or_else(String::new, |error| format!(": {error}"));
        return Outcome::Unavailable {
            message: format!("output '{output}' was not generated{reason}"),
        };
    }
    let count = match &reference.target {
        ReferenceTarget::Faces(selector) => part
            .select_faces(session, generated, output, selector)
            .map(|found| found.len()),
        ReferenceTarget::Edges(selector) => part
            .select_edges(session, generated, output, selector)
            .map(|found| found.len()),
    };
    match count {
        Err(error) => error.into(),
        Ok(matched) => match matched.cmp(&expected) {
            Ordering::Equal => Outcome::Resolved {
                matched: Some(matched),
                geometry: None,
            },
            Ordering::Less => Outcome::Missing {
                message: format!("expected {expected} matches, found {matched}"),
            },
            Ordering::Greater => Outcome::Ambiguous {
                message: format!("expected {expected} matches, found {matched}"),
            },
        },
    }
}

type DatumResults = BTreeMap<String, Result<ResolvedDatum, ModelError>>;

fn datum(
    session: &Session,
    part: &PartInstance<'_>,
    generated: &GeneratedResult<'_>,
    name: &str,
    planes: &mut Option<Result<DatumResults, ModelError>>,
) -> Outcome {
    let Some(datum) = part.definition.datums.iter().find(|datum| datum.id == name) else {
        return Outcome::Missing {
            message: format!("unknown datum '{name}'"),
        };
    };
    let result = if datum.kind.is_plane() {
        let planes = planes.get_or_insert_with(|| {
            part.datum_planes(session, generated)
                .map(|rows| rows.into_iter().collect())
        });
        match planes {
            Ok(rows) => rows.get(name).expect("indexed plane datum").clone(),
            Err(error) => Err(error.clone()),
        }
    } else {
        part.resolved_parameters()
            .and_then(|parameters| datum.kind.evaluate(&parameters))
    };
    match result {
        Ok(value) => Outcome::Resolved {
            matched: None,
            geometry: Some(datum_geometry(value)),
        },
        Err(error) => error.into(),
    }
}

fn datum_geometry(datum: ResolvedDatum) -> Value {
    let xyz = |v: Vec3| [v.x, v.y, v.z];
    match datum {
        ResolvedDatum::Point { origin } => json!({"kind": "point", "origin_mm": xyz(origin)}),
        ResolvedDatum::Axis { origin, direction } => {
            json!({"kind": "axis", "origin_mm": xyz(origin), "direction": xyz(direction)})
        }
        ResolvedDatum::Plane { origin, normal } => {
            json!({"kind": "plane", "origin_mm": xyz(origin), "normal": xyz(normal)})
        }
    }
}
