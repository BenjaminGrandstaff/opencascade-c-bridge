//! Shared feature impact and nonrecursive revision history at document scale.
use occt_parametric::*;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

fn document() -> ModelDocument {
    let family = FamilyDefinition {
        history: Default::default(),
        references: Vec::new(),
        feature_colors: Default::default(),
        assumptions: Vec::new(),
        id: "part".into(),
        version: 1,
        parameters: vec![ParameterDefinition {
            id: "width".into(),
            parameter_type: ParameterType::Scalar(Dimension::Length),
            default: ParameterValue::Scalar(Quantity::length(10.0, LengthUnit::Millimeter)),
            minimum: None,
            maximum: None,
        }],
        derived_parameters: vec![],
        derived_vector_parameters: vec![],
        constraints: vec![],
        requirements: vec![],
        datums: vec![],
        features: (0..100)
            .map(|index| FeatureDefinition {
                id: format!("feature-{index:03}"),
                operation: if index == 0 {
                    FeatureOperation::Box(BoxOperation {
                        origin: VectorExpr::Literal(VectorQuantity::lengths(
                            0.0,
                            0.0,
                            0.0,
                            LengthUnit::Millimeter,
                        )),
                        size: VectorExpr::Components {
                            x: ScalarExpr::Parameter("width".into()),
                            y: ScalarExpr::Literal(Quantity::length(10.0, LengthUnit::Millimeter)),
                            z: ScalarExpr::Literal(Quantity::length(10.0, LengthUnit::Millimeter)),
                        },
                    })
                } else {
                    FeatureOperation::Translate(TranslateOperation {
                        input: format!("feature-{:03}", index - 1),
                        offset: VectorExpr::Literal(VectorQuantity::lengths(
                            1.0,
                            0.0,
                            0.0,
                            LengthUnit::Millimeter,
                        )),
                    })
                },
            })
            .collect(),
    };
    let mut graph = InstanceGraph::new(&family);
    graph.add_base("source", HashMap::new(), "bench").unwrap();
    for index in 0..9_999 {
        graph
            .add_clone(
                format!("clone-{index:05}"),
                "source",
                HashMap::new(),
                "bench",
            )
            .unwrap();
    }
    ModelDocument::from_graph(&graph)
}
fn main() {
    feature_timeline_scale();
    timeline_branch_scale();
    let base = document();
    let mut after = base.clone();
    if let InstanceNode::Base { overrides, .. } = after
        .instances
        .iter_mut()
        .find(|node| node.id() == "source")
        .unwrap()
    {
        overrides.insert(
            "width".into(),
            ParameterValue::Scalar(Quantity::length(15.0, LengthUnit::Millimeter)),
        );
    }
    let start = Instant::now();
    let report = base.change_impact(&after).unwrap();
    assert_eq!(report.instances.len(), 10_000);
    assert!(
        report
            .instances
            .iter()
            .all(|impact| impact.features.len() == 100 && impact.parameters == ["width"])
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(10),
        "impact exceeded 10s budget: {elapsed:?}"
    );
    println!(
        "PASS: 10,000 inherited instances, 100 dependent features, shared impact walk: {elapsed:.3?} (10s budget); no kernel handles"
    );

    // 1,000 requirements tracing 100 assumptions, ten each; restating one
    // assumption flags exactly its ten requirements on every instance.
    let mut traced = base.clone();
    traced.family.assumptions = (0..100)
        .map(|index| Assumption {
            id: format!("a-{index:03}"),
            statement: "stated".into(),
            provenance: "bench".into(),
        })
        .collect();
    traced.family.requirements = (0..1_000)
        .map(|index| Requirement {
            id: format!("r-{index:04}"),
            version: 1,
            kind: RequirementKind::Functional,
            priority: RequirementPriority::Advisory,
            statement: "holds".into(),
            rule: VerificationRule::ShapeValid {
                output: format!("feature-{:03}", index % 100),
            },
            provenance: "bench".into(),
            traces: vec![TraceTarget::Assumption(format!("a-{:03}", index % 100))],
        })
        .collect();
    let mut restated = traced.clone();
    restated.family.assumptions[7].statement = "restated".into();
    let start = Instant::now();
    let report = traced.change_impact(&restated).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(report.instances.len(), 10_000);
    assert!(report.instances.iter().all(|impact| {
        impact.features.is_empty()
            && impact.requirements.len() == 10
            && impact.requirements.iter().all(|id| id.ends_with('7'))
    }));
    assert!(
        elapsed < Duration::from_secs(10),
        "traced impact exceeded 10s budget: {elapsed:?}"
    );
    println!(
        "PASS: 10,000 instances, 1,000 traced requirements, one restated assumption flags 10 each: {elapsed:.3?} (10s budget)"
    );

    let mut history_base = base;
    let change = DocumentChange {
        path: vec![
            DocumentPathSegment::Field("family".into()),
            DocumentPathSegment::Field("version".into()),
        ],
        before: Some(serde_json::json!(1)),
        after: Some(serde_json::json!(2)),
    };
    history_base.revisions = (0..10_000)
        .map(|index| DocumentRevision {
            metadata: RevisionMetadata {
                id: format!("r-{index:05}"),
                author: "bench".into(),
                recorded_at: "2026-10-03".into(),
                message: "Edit".into(),
            },
            parent: (index != 0).then(|| format!("r-{:05}", index - 1)),
            changes: vec![change.clone()],
        })
        .collect();
    let mut history_after = history_base.clone();
    history_after.family.version += 1;
    let start = Instant::now();
    let revision = history_after
        .record_revision(
            &history_base,
            RevisionMetadata {
                id: "new".into(),
                author: "bench".into(),
                recorded_at: "2026-10-03".into(),
                message: "New edit".into(),
            },
        )
        .unwrap();
    assert_eq!(revision.parent.as_deref(), Some("r-09999"));
    assert_eq!(revision.changes.len(), 1);
    assert_eq!(history_after.revisions.len(), 10_001);
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(10),
        "revision exceeded 10s budget: {elapsed:?}"
    );
    println!(
        "PASS: append after 10,000 revisions in a 10,000-instance document: {elapsed:.3?} (10s budget); history excluded from change payload"
    );
}

/// Reverse declaration order exercises transitive blocking without quadratic passes.
fn feature_timeline_scale() {
    let mut family = document().family;
    let root = family.features[0].clone();
    family.features = (1..10_000)
        .rev()
        .map(|i| FeatureDefinition {
            id: format!("feature-{i:03}"),
            operation: FeatureOperation::Translate(TranslateOperation {
                input: format!("feature-{:03}", i - 1),
                offset: VectorExpr::Literal(VectorQuantity::lengths(
                    1.0,
                    0.0,
                    0.0,
                    LengthUnit::Millimeter,
                )),
            }),
        })
        .collect();
    family.features.push(root);
    family.history.suppressed = vec!["feature-000".into()];
    let start = Instant::now();
    for _ in 0..100 {
        let states = family.history_states().unwrap();
        assert_eq!(states.len(), 10_000);
        assert_eq!(
            states
                .iter()
                .filter(|(_, s)| matches!(s, FeatureState::Blocked { .. }))
                .count(),
            9_999
        );
    }
    let elapsed = start.elapsed();
    println!("100 history state walks across 10,000 reverse-ordered features: {elapsed:?} / 5 s");
    assert!(elapsed < Duration::from_secs(5));
}

/// Branch switches swap a 5,000-feature tail of a 10,000-feature family; each
/// switch and its validation are linear in the features.
fn timeline_branch_scale() {
    let mut family = document().family;
    let root = family.features[0].clone();
    let mut features = vec![FeatureDefinition {
        id: "feature-0000".into(),
        operation: root.operation.clone(),
    }];
    features.extend((1..10_000).map(|i| FeatureDefinition {
        id: format!("feature-{i:04}"),
        operation: FeatureOperation::Translate(TranslateOperation {
            input: format!("feature-{:04}", i - 1),
            offset: VectorExpr::Literal(VectorQuantity::lengths(
                1.0,
                0.0,
                0.0,
                LengthUnit::Millimeter,
            )),
        }),
    }));
    family.features = features;
    family.create_branch("alt", Some("feature-4999")).unwrap();
    for i in 0..100 {
        family.bookmark_timeline(&format!("mark {i}")).unwrap();
    }
    let start = Instant::now();
    for i in 0..100 {
        family
            .switch_branch(if i % 2 == 0 { "alt" } else { "main" })
            .unwrap();
        family.validate_timeline().unwrap();
        assert_eq!(family.features.len(), 10_000);
    }
    let elapsed = start.elapsed();
    println!("100 branch switches of a 5,000-feature tail with validation: {elapsed:?} / 5 s");
    assert!(elapsed < Duration::from_secs(5));
}
