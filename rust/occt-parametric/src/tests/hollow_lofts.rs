//! Explicit inner section tracks for tapered native hollow transitions.
use super::*;
use occt_bridge::{HistoryRelation, ShapeType};
fn document() -> ModelDocument {
    let request: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tools/model/hollow-loft.request.json"
    ))
    .unwrap();
    ModelDocument::from_json(&request["model"].to_string()).unwrap()
}
fn part(document: &ModelDocument) -> PartInstance<'_> {
    PartInstance {
        id: "duct".into(),
        definition: &document.family,
        overrides: HashMap::new(),
        provenance: "test".into(),
    }
}
#[test]
fn hollow_lofts_have_exact_frustum_volume_and_inner_outer_wall_history() {
    let session = Session::new().unwrap();
    let mut document = document();
    for ruled in [true, false] {
        let FeatureOperation::ProfileLoft(ProfileLoftOperation { ruled: mode, .. }) =
            &mut document.family.features[0].operation
        else {
            panic!()
        };
        *mode = ruled;
        let generated = part(&document).regenerate(&session).unwrap();
        let body = generated.shape("body").unwrap();
        assert_eq!(session.shape_type(body).unwrap(), ShapeType::Solid);
        assert!(session.is_valid(body).unwrap());
        assert!((session.volume(body).unwrap() - 560.0 * std::f64::consts::PI).abs() < 1e-6);
        for id in ["lower", "lower-bore"] {
            let source = generated.shape(id).unwrap();
            let edge = session.subshape(source, ShapeType::Edge, 0).unwrap();
            assert_eq!(session.subshape_count(source, ShapeType::Edge).unwrap(), 1);
            let count = session
                .history_count(body, &edge, HistoryRelation::Generated)
                .unwrap();
            assert!(count > 0, "{id} wall history lost");
            for index in 0..count {
                let face = session
                    .history(body, &edge, HistoryRelation::Generated, index)
                    .unwrap();
                assert_eq!(session.shape_type(&face).unwrap(), ShapeType::Face);
            }
        }
        drop(generated);
        assert_eq!(session.shape_count().unwrap(), 0);
    }
}
#[test]
fn bore_edits_rebuild_only_the_changed_section_and_loft_and_keep_accepted_results_on_failure() {
    let session = Session::new().unwrap();
    let document = document();
    let mut instance = part(&document);
    let first = instance.regenerate(&session).unwrap();
    instance.overrides.insert(
        "lower_bore_radius".into(),
        ParameterValue::Scalar(Quantity::length(3.0, LengthUnit::Millimeter)),
    );
    let second = instance.regenerate_incremental(&session, &first).unwrap();
    assert_eq!(
        second.regeneration.reused,
        vec!["lower", "upper", "upper-bore"]
    );
    assert_eq!(second.regeneration.rebuilt, vec!["lower-bore", "body"]);
    assert!(
        (session.volume(second.shape("body").unwrap()).unwrap() - 620.0 * std::f64::consts::PI)
            .abs()
            < 1e-6
    );
    let count = session.shape_count().unwrap();
    instance.overrides.insert(
        "lower_bore_radius".into(),
        ParameterValue::Scalar(Quantity::length(8.0, LengthUnit::Millimeter)),
    );
    assert!(instance.regenerate_incremental(&session, &second).is_err());
    assert!(session.is_valid(second.shape("body").unwrap()).unwrap());
    assert_eq!(session.shape_count().unwrap(), count);
    assert_eq!(
        ModelDocument::from_json(&document.to_json_pretty().unwrap()).unwrap(),
        document
    );
    drop((first, second));
    assert_eq!(session.shape_count().unwrap(), 0);
}
#[test]
fn mismatched_counts_duplicate_tracks_and_shifted_section_planes_are_rejected_without_leaks() {
    let session = Session::new().unwrap();
    for holes in [
        vec![vec![]],
        vec![vec!["lower-bore"]],
        vec![
            vec!["lower-bore", "upper-bore"],
            vec!["lower-bore", "upper-bore"],
        ],
        vec![vec!["lower", "upper-bore"]],
    ] {
        let mut document = document();
        let FeatureOperation::ProfileLoft(ProfileLoftOperation { holes: tracks, .. }) =
            &mut document.family.features[0].operation
        else {
            panic!()
        };
        *tracks = holes
            .into_iter()
            .map(|t| t.into_iter().map(str::to_owned).collect())
            .collect();
        assert!(part(&document).regenerate(&session).is_err());
        assert_eq!(session.shape_count().unwrap(), 0);
    }
    let mut document = document();
    let FeatureOperation::SketchWire(SketchWireOperation { sketch }) =
        &mut document.family.features[4].operation
    else {
        panic!()
    };
    sketch.origin = VectorExpr::Literal(VectorQuantity::lengths(
        0.0,
        0.0,
        15.0,
        LengthUnit::Millimeter,
    ));
    let error = part(&document).regenerate(&session).err().unwrap();
    assert!(
        error.message.contains("loft section 1"),
        "{}",
        error.message
    );
    assert_eq!(session.shape_count().unwrap(), 0);
}
#[test]
fn crossing_hole_tracks_fail_even_when_their_station_profiles_are_disjoint() {
    let session = Session::new().unwrap();
    let mut document = document();
    for p in &mut document.family.parameters {
        if p.id == "lower_bore_radius" || p.id == "upper_bore_radius" {
            p.default = ParameterValue::Scalar(Quantity::length(0.5, LengthUnit::Millimeter));
        }
    }
    for (id, input, x) in [
        ("a-lower", "lower-bore", -2.0),
        ("a-upper", "upper-bore", 2.0),
        ("b-lower", "lower-bore", 2.0),
        ("b-upper", "upper-bore", -2.0),
    ] {
        document.family.features.push(FeatureDefinition {
            id: id.into(),
            operation: FeatureOperation::Translate(TranslateOperation {
                input: input.into(),
                offset: VectorExpr::Literal(VectorQuantity::lengths(
                    x,
                    0.0,
                    0.0,
                    LengthUnit::Millimeter,
                )),
            }),
        });
    }
    let FeatureOperation::ProfileLoft(ProfileLoftOperation { holes, .. }) =
        &mut document.family.features[0].operation
    else {
        panic!()
    };
    *holes = vec![
        vec!["a-lower".into(), "a-upper".into()],
        vec!["b-lower".into(), "b-upper".into()],
    ];
    let error = part(&document).regenerate(&session).err().unwrap();
    assert!(
        error.message.contains("overlap or touch"),
        "{}",
        error.message
    );
    assert_eq!(session.shape_count().unwrap(), 0);
}
#[test]
fn older_profile_lofts_without_hole_tracks_keep_their_solid_behavior() {
    let mut json: serde_json::Value =
        serde_json::from_str(&document().to_json_pretty().unwrap()).unwrap();
    json["schema_version"] = serde_json::json!(79);
    json["family"]["features"][0]["operation"]["profile_loft"]
        .as_object_mut()
        .unwrap()
        .remove("holes");
    let document = ModelDocument::from_json(&json.to_string()).unwrap();
    assert_eq!(document.schema_version, CURRENT_SCHEMA_VERSION);
    let FeatureOperation::ProfileLoft(ProfileLoftOperation { holes, .. }) =
        &document.family.features[0].operation
    else {
        panic!()
    };
    assert!(holes.is_empty());
    let session = Session::new().unwrap();
    let generated = part(&document).regenerate(&session).unwrap();
    assert!(
        (session.volume(generated.shape("body").unwrap()).unwrap()
            - 20.0 * std::f64::consts::PI * 112.0 / 3.0)
            .abs()
            < 1e-6
    );
}

#[test]
fn constrained_hollow_lofts_interpolate_both_tracks_without_losing_wall_history() {
    let session = Session::new().unwrap();
    let mut doc = document();
    let FeatureOperation::ProfileLoft(ProfileLoftOperation {
        ruled,
        start_constraint,
        end_constraint,
        correspondence,
        ..
    }) = &mut doc.family.features[0].operation
    else {
        panic!()
    };
    *ruled = false;
    let constraint = Box::new(LoftEndConstraint {
        direction: Some(VectorExpr::Literal(VectorQuantity::scalars(0., 0., 1.))),
        normal_to_profile: false,
        magnitude: ScalarExpr::Parameter("height".into()),
    });
    *start_constraint = Some(constraint.clone());
    *end_constraint = Some(constraint);
    // Move both outer and inner periodic seams, with independently reversed hole traversal.
    for (id, radius, z, reverse) in [
        ("lower", "lower_radius", 0., false),
        ("upper", "upper_radius", 20., false),
        ("lower-bore", "lower_bore_radius", 0., true),
        ("upper-bore", "upper_bore_radius", 20., true),
    ] {
        correspondence.insert(
            id.into(),
            LoftProfileAlignment {
                split_points: Vec::new(),
                reverse,
                start_point: Some(VectorExpr::Components {
                    x: ScalarExpr::Literal(Quantity::length(0., LengthUnit::Millimeter)),
                    y: ScalarExpr::Parameter(radius.into()),
                    z: ScalarExpr::Literal(Quantity::length(z, LengthUnit::Millimeter)),
                }),
            },
        );
    }
    let generated = part(&doc).regenerate(&session).unwrap();
    let handles = session.shape_count().unwrap();
    let seams = generated
        .loft_profile_seams(
            &session,
            &doc.family.features[0].operation,
            &part(&doc).resolved_parameters().unwrap(),
        )
        .unwrap();
    assert_eq!(seams.len(), 4);
    assert_eq!(session.shape_count().unwrap(), handles);
    assert_eq!(seams[2].hole, Some(0));
    assert!(seams[2].reverse);
    assert!(seams[2].points[0].x.abs() < 1e-7);
    assert!((seams[2].points[0].y - 4.).abs() < 1e-7);
    let body = generated.shape("body").unwrap();
    let expected = 20. * std::f64::consts::PI * (64. - 32. + 16. * 13. / 35.) * 0.75;
    assert!((session.volume(body).unwrap() - expected).abs() < 1e-4);
    for id in ["lower", "lower-bore"] {
        let edge = session
            .subshape(generated.shape(id).unwrap(), ShapeType::Edge, 0)
            .unwrap();
        assert!(
            session
                .history_count(body, &edge, HistoryRelation::Generated)
                .unwrap()
                > 0
        );
    }
}

#[test]
fn exact_partitions_work_for_outer_and_bore_tracks_with_original_wall_history() {
    let template: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tools/model/partitioned-profile-loft.request.json"
    ))
    .unwrap();
    let mut value = serde_json::to_value(document()).unwrap();
    let loft = &mut value["family"]["features"][0]["operation"]["profile_loft"];
    loft["ruled"] = serde_json::json!(false);
    for key in ["start_constraint", "end_constraint"] {
        loft[key] =
            template["model"]["family"]["features"][0]["operation"]["profile_loft"][key].clone();
    }
    let splits = &template["model"]["family"]["features"][0]["operation"]["profile_loft"]["correspondence"]
        ["lower"]["split_points"];
    for (id, radius, upper) in [
        ("lower", "lower_radius", false),
        ("upper", "upper_radius", true),
        ("lower-bore", "lower_bore_radius", false),
        ("upper-bore", "upper_bore_radius", true),
    ] {
        let mut points: serde_json::Value =
            serde_json::from_str(&splits.to_string().replace("lower_radius", radius)).unwrap();
        if upper {
            for p in points.as_array_mut().unwrap() {
                p["components"]["z"] = serde_json::json!({"parameter":"height"});
            }
        }
        loft["correspondence"][id] = serde_json::json!({"split_points":points});
    }
    let doc = ModelDocument::from_json(&value.to_string()).unwrap();
    let session = Session::new().unwrap();
    let generated = part(&doc).regenerate(&session).unwrap();
    let body = generated.shape("body").unwrap();
    let expected = 20. * std::f64::consts::PI * (64. - 32. + 16. * 13. / 35.) * 0.75;
    assert!((session.volume(body).unwrap() - expected).abs() < 1e-4);
    for id in ["lower", "lower-bore"] {
        assert_eq!(
            session
                .subshape_count(generated.shape(id).unwrap(), ShapeType::Edge)
                .unwrap(),
            1
        );
        let edge = session
            .subshape(generated.shape(id).unwrap(), ShapeType::Edge, 0)
            .unwrap();
        assert_eq!(
            session
                .history_count(body, &edge, HistoryRelation::Generated)
                .unwrap(),
            4
        );
    }
}
