//! Every example model rebuilds with the same topology order every time.
//!
//! OCCT operations can return faces in an order that follows memory
//! addresses (hollow and offset did, on stable-sketch-references), so a rebuild
//! could renumber faces and change outputs. This rebuilds each example document
//! three times, each in a fresh session after a different heap shift, and
//! compares the order of faces, edges, and vertices in every feature output of
//! every instance. A document that fails must fail the same way every time.

//!
//! This is its own test binary, run after the library's tests, so its busy
//! threads do not slow the library's timing tests.

use occt_bridge::{Session, Shape, ShapeType};
use occt_parametric::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The orders OCCT varied changed on nearly every call, so two builds catch
/// them; a third improves the odds for an order that varies only sometimes.
/// Each build adds about 3 s to this test.
const BUILDS: usize = 3;

type Fingerprints = BTreeMap<(String, String), Vec<[i64; 6]>>;

/// Bounds of every face, edge, and vertex of `shape`, in order, to 1e-6.
fn fingerprint(session: &Session, shape: &Shape<'_>) -> Vec<[i64; 6]> {
    let mut print = Vec::new();
    for kind in [ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
        for part in session.subshapes(shape, kind).unwrap() {
            let b = session.bounds(&part).unwrap();
            print.push(
                [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
                    .map(|value| (value * 1e6).round() as i64),
            );
        }
    }
    print
}

/// Fingerprints of every (instance, feature) output, or the build's error.
fn build(document: &ModelDocument, shift: usize) -> Result<Fingerprints, String> {
    let held: Vec<Box<[u8]>> = (0..shift * 37)
        .map(|i| vec![0; 8 + (i * 53) % 300].into_boxed_slice())
        .collect();
    let session = Session::new().map_err(|error| error.to_string())?;
    let mut graph = document.instance_graph().map_err(|e| e.to_string())?;
    let generation = graph.regenerate_all(&session).map_err(|e| e.to_string())?;
    let mut prints = BTreeMap::new();
    for (instance, result) in generation.instances() {
        for output in result.named_outputs() {
            let shape = result.shape(output).unwrap();
            prints.insert(
                (instance.to_string(), output.to_string()),
                fingerprint(&session, shape),
            );
        }
    }
    drop(held);
    Ok(prints)
}

/// The model documents a request or document file holds: its `model`, the
/// documents of a merge request, or the file itself.
fn documents(path: &Path) -> Vec<(String, ModelDocument)> {
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let mut found = Vec::new();
    if value.get("schema_version").is_some() {
        found.push((name.clone(), value.clone()));
    }
    for (key, member) in value.as_object().into_iter().flatten() {
        if member.get("schema_version").is_some() {
            found.push((format!("{name} {key}"), member.clone()));
        }
    }
    found
        .into_iter()
        .map(|(label, model)| {
            let document = ModelDocument::from_json(&model.to_string())
                .unwrap_or_else(|error| panic!("{label}: {error}"));
            (label, document)
        })
        .collect()
}

/// What varied between the builds of one document, or nothing.
fn instability(
    label: &str,
    document: &ModelDocument,
    builds: Vec<Result<Fingerprints, String>>,
) -> Vec<String> {
    if builds.iter().any(Result::is_err) {
        let outcomes: BTreeSet<_> = builds.iter().map(|b| b.as_ref().err()).collect();
        return if outcomes.len() == 1 {
            Vec::new()
        } else {
            vec![format!("{label}: builds disagree on failing: {outcomes:?}")]
        };
    }
    let builds: Vec<_> = builds.into_iter().map(Result::unwrap).collect();
    let operations: BTreeMap<&str, &FeatureOperation> = std::iter::once(&document.family)
        .chain(&document.additional_families)
        .flat_map(|family| &family.features)
        .map(|feature| (feature.id.as_str(), &feature.operation))
        .collect();
    let keys: BTreeSet<_> = builds.iter().flat_map(|b| b.keys()).collect();
    let unstable: BTreeSet<_> = keys
        .into_iter()
        .filter(|key| builds.iter().any(|b| b.get(*key) != builds[0].get(*key)))
        .collect();
    unstable
        .iter()
        .filter_map(|(instance, feature)| {
            // Report causes only: outputs none of whose inputs varied.
            let operation = operations.get(feature.as_str());
            let caused_upstream = operation.is_some_and(|operation| {
                operation
                    .dependencies()
                    .iter()
                    .any(|input| unstable.contains(&(instance.clone(), input.to_string())))
            });
            (!caused_upstream).then(|| {
                let kind = operation
                    .map(|operation| serde_json::to_value(operation).unwrap())
                    .and_then(|value| value.as_object()?.keys().next().cloned())
                    .unwrap_or_default();
                format!("{label}: instance '{instance}' feature '{feature}' ({kind})")
            })
        })
        .collect()
}

fn example_files() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files: Vec<_> = std::fs::read_dir(root.join("tools/model"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with(".request.json"))
        .chain([
            root.join("tools/drawing-export/dimension-layout.model.json"),
            root.join("tools/joint-branches/example.model.json"),
        ])
        .collect();
    files.sort();
    files
}

#[test]
fn every_example_rebuilds_with_one_topology_order() {
    let documents: Vec<_> = example_files()
        .iter()
        .flat_map(|path| documents(path))
        .collect();
    assert!(
        documents.len() > 100,
        "found only {} documents",
        documents.len()
    );
    // Each build is its own task, so one slow document's builds run side by
    // side. Larger documents, which tend to build slowest, start first; the
    // largest single build bounds this test's time.
    let mut tasks: Vec<(usize, usize)> = (0..documents.len())
        .flat_map(|document| (0..BUILDS).map(move |shift| (document, shift)))
        .collect();
    let sizes: Vec<usize> = documents
        .iter()
        .map(|(_, document)| serde_json::to_string(document).unwrap().len())
        .collect();
    tasks.sort_by_key(|&(document, shift)| (std::cmp::Reverse(sizes[document]), document, shift));
    let results: Vec<Vec<std::sync::OnceLock<Result<Fingerprints, String>>>> = documents
        .iter()
        .map(|_| (0..BUILDS).map(|_| std::sync::OnceLock::new()).collect())
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(&(document, shift)) =
                    tasks.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let built = build(&documents[document].1, shift);
                    results[document][shift].set(built).unwrap();
                }
            });
        }
    });
    let mut problems: Vec<String> = documents
        .iter()
        .zip(results)
        .flat_map(|((label, document), builds)| {
            let builds = builds
                .into_iter()
                .map(|build| build.into_inner().unwrap())
                .collect();
            instability(label, document, builds)
        })
        .collect();
    problems.sort();
    assert!(
        problems.is_empty(),
        "feature outputs whose topology order changed between rebuilds:\n{}",
        problems.join("\n")
    );
}
