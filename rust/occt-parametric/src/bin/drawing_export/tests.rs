use super::*;
use occt_parametric::*;
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

fn fixture() -> (ModelDocument, DrawingDefinition) {
    let family = FamilyDefinition {
        history: Default::default(),
        references: Vec::new(),
        feature_colors: Default::default(),
        assumptions: Vec::new(),
        id: "part".into(),
        version: 1,
        parameters: vec![],
        derived_parameters: vec![],
        derived_vector_parameters: vec![],
        constraints: vec![],
        requirements: vec![],
        datums: vec![],
        features: vec![FeatureDefinition {
            id: "body".into(),
            operation: FeatureOperation::Box(BoxOperation {
                origin: VectorExpr::Literal(VectorQuantity::lengths(
                    0.0,
                    0.0,
                    0.0,
                    LengthUnit::Millimeter,
                )),
                size: VectorExpr::Literal(VectorQuantity::lengths(
                    10.0,
                    20.0,
                    30.0,
                    LengthUnit::Millimeter,
                )),
            }),
        }],
    };
    let mut graph = InstanceGraph::new(&family);
    graph.add_base("part", HashMap::new(), "test").unwrap();
    let drawing = DrawingDefinition {
        annotation_views: Vec::new(),
        dataset: None,
        approval_workflow: None,
        datum_reference_frames: Vec::new(),
        datum_features: Vec::new(),
        feature_control_frames: Vec::new(),
        surface_textures: Vec::new(),
        parts_list: None,
        balloons: Vec::new(),
        releases: Vec::new(),
        revision_table: None,
        sheet: None,
        id: "../../unsafe-filename".into(),
        title: "Section template".into(),
        paper_size_mm: [100.0, 100.0],
        views: vec![DrawingView {
            id: "profile".into(),
            outputs: vec![InstanceOutputRef {
                instance: "part".into(),
                output: "body".into(),
            }],
            origin: VectorQuantity::lengths(0.0, 0.0, 15.0, LengthUnit::Millimeter),
            direction: VectorQuantity::scalars(0.0, 0.0, 1.0),
            x_axis: VectorQuantity::scalars(1.0, 0.0, 0.0),
            paper_origin_mm: [20.0, 40.0],
            scale: 1.0,
            show_hidden: false,
            kind: DrawingViewKind::Slice,
            detail: None,
            material_hatching: Default::default(),
            thread_representation: false,
            hatching: None,
        }],
        guides: Vec::new(),
        dimensions: vec![],
        notes: vec![],
        metadata: BTreeMap::new(),
    };
    (ModelDocument::from_graph(&graph), drawing)
}
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "occb-drawing-export-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn inputs(
    directory: &Directory,
    document: &ModelDocument,
    drawings: &[DrawingDefinition],
) -> Vec<OsString> {
    let model = directory.0.join("source.json");
    let setup = directory.0.join("setup.json");
    fs::write(&model, document.to_json_pretty().unwrap()).unwrap();
    fs::write(&setup,json!({"schema":"occb-drawing-export-v1","drawings":drawings,"options":{"curve_samples":8,"maximum_vertices":1000}}).to_string()).unwrap();
    vec![
        model.into_os_string(),
        setup.into_os_string(),
        directory.0.join("output").into_os_string(),
    ]
}

#[test]
fn command_exports_numbered_files_and_reloadable_drawings_without_overwriting_input() {
    let (document, drawing) = fixture();
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[drawing]);
    let before = fs::read(&args[0]).unwrap();
    run(&args).unwrap();
    let output = Path::new(&args[2]);
    assert!(
        fs::read_to_string(output.join("0001.dxf"))
            .unwrap()
            .contains("$INSUNITS")
    );
    assert!(
        fs::read_to_string(output.join("0001.svg"))
            .unwrap()
            .contains("width=\"100mm\"")
    );
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(output.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["drawings"][0]["polylines"], 4);
    assert_eq!(manifest["drawings"][0]["empty"], false);
    let loaded =
        ModelDocument::from_json(&fs::read_to_string(output.join("drawings.model.json")).unwrap())
            .unwrap();
    assert_eq!(loaded.drawings.len(), 1);
    assert_eq!(loaded.family, document.family);
    assert_eq!(fs::read(&args[0]).unwrap(), before);
    assert!(run(&args).is_err());
    assert!(run(&[]).is_err());
}

#[test]
fn stored_drawings_are_used_and_conflicting_definitions_or_budget_failures_publish_nothing() {
    let (mut document, drawing) = fixture();
    document.drawings.push(drawing.clone());
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[]);
    run(&args).unwrap();
    let mut changed = drawing.clone();
    changed.title = "Different".into();
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[changed]);
    assert!(run(&args).unwrap_err().to_string().contains("conflicts"));
    assert!(!Path::new(&args[2]).exists());
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[drawing]);
    fs::write(
        &args[1],
        json!({"schema":"occb-drawing-export-v1","options":{"maximum_vertices":10}}).to_string(),
    )
    .unwrap();
    assert!(run(&args).is_err());
    assert!(!Path::new(&args[2]).exists());
    fs::write(&args[1], json!({"schema":"future"}).to_string()).unwrap();
    assert!(run(&args).is_err());
    let (document, _) = fixture();
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[]);
    assert!(run(&args).is_err());
}

#[test]
fn command_exact_curves_are_counted_as_nonempty_geometry() {
    let (document, drawing) = fixture();
    let directory = Directory::new();
    let args = inputs(&directory, &document, &[drawing]);
    let mut setup: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&args[1]).unwrap()).unwrap();
    setup["options"]["exact_curves"] = json!(true);
    fs::write(&args[1], setup.to_string()).unwrap();
    run(&args).unwrap();
    let output = Path::new(&args[2]);
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(output.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["drawings"][0]["curves"], 4);
    assert_eq!(manifest["drawings"][0]["polylines"], 0);
    assert_eq!(manifest["drawings"][0]["empty"], false);
    assert_eq!(
        fs::read_to_string(output.join("0001.dxf"))
            .unwrap()
            .matches("0\nLINE\n")
            .count(),
        4
    );
}

#[test]
fn sheet_conventions_example_exports_zones_lettering_and_line_weights() {
    let directory = Directory::new();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/drawing-export");
    let args = vec![
        examples
            .join("dimension-layout.model.json")
            .into_os_string(),
        examples
            .join("sheet-conventions-example.json")
            .into_os_string(),
        directory.0.join("output").into_os_string(),
    ];
    run(&args).unwrap();
    let output = Path::new(&args[2]);
    for (page, size, zone_count) in [
        ("0001", "ANSI B", 2 * (8 + 4)),
        ("0002", "ISO A3", 2 * (8 + 6)),
    ] {
        let svg = fs::read_to_string(output.join(format!("{page}.svg"))).unwrap();
        assert!(svg.contains(&format!("SIZE: {size}")));
        assert!(svg.contains("stroke-width=\"0.7\"") && svg.contains("stroke-width=\"0.35\""));
        let dxf = fs::read_to_string(output.join(format!("{page}.dxf"))).unwrap();
        assert!(dxf.contains("\n370\n70\n") && dxf.contains("\n370\n35\n"));
        // Zone labels are the only 6 mm text on either sheet.
        assert_eq!(svg.matches("font-size=\"6\"").count(), zone_count, "{page}");
    }
    let loaded =
        ModelDocument::from_json(&fs::read_to_string(output.join("drawings.model.json")).unwrap())
            .unwrap();
    let sheets: Vec<_> = loaded
        .drawings
        .iter()
        .filter_map(|drawing| drawing.sheet.as_ref())
        .collect();
    assert_eq!(sheets.len(), 2);
    assert!(
        sheets
            .iter()
            .all(|sheet| sheet.lettering == Some(SheetLettering::Standard))
    );
}
