# opencascade-c-bridge

A small, stable C ABI over Open Cascade (OCCT), designed to be wrapped safely
from Rust and other languages. Open Cascade C++ objects never cross the ABI.
On top of it sits a parametric CAD engine: versioned JSON documents for
sketches, solids, sheet metal, assemblies and drawings. Tools can author
models with `occt-model` and its MCP server. The companion
[OCCT Studio](https://github.com/BenjaminGrandstaff/occt-studio) provides
interactive editing in the browser.

The current C ABI version is **87** and the document schema is **187**.

## Status

| Layer | Version | State |
|---|---|---|
| C ABI (`src/`, `include/`) | ABI 87 | Stable; exact version match required |
| `occt-bridge` (safe Rust wrapper) | ABI 87 | Covers the full ABI |
| `occt-parametric-core` (kernel-free) | Schema 187 | Definitions, documents, solving and checks without OCCT |
| `occt-parametric` (kernel regeneration) | Schema 187 | Active development |
| [OCCT Studio](https://github.com/BenjaminGrandstaff/occt-studio) | — | Browser client for the local model API |

Tests: C 8/8, bridge 221, parametric core 86, kernel 829, example order scan 1, view command 110,
model command 118 and MCP Python 31, all passing. The scale
benchmark suite covers geometry, document operations, sketch authoring, MCP
and model-command publication, with enforced time budgets. Formatting and Clippy are clean across all crates. Full
gate results and history live in [the roadmap](ROADMAP.md#current-status).

Recently landed:

- **Imported STEP editing (schema 187, ABI 87):** use `occt-model --import-step`
  to start a model from one STEP solid, then replace a planar mounting face by trimming to a new plane.
  Downstream face references follow the edit, and guarded source updates
  report failed selections. [Imported solids and direct editing](docs/DIRECT_EDITING.md)

- **Joint hole callouts:** drawing hole callouts can name a fastened joint's
  holes in a part (`4× Ø4.200 mm FULL DIA DEPTH 10.600 mm; … THREAD M5x0.8`),
  measured on the generated parts. Tapped joint holes get thread lines, and
  inspection reports measure the callouts. See
  [drawings](docs/DRAWINGS.md).
- **Hardware and templates in the studio:** the solid editor fastens solids
  with screws by clicking screw positions, previews the chosen screw and
  parts list, and inserts single catalog parts on a clicked face. A
  Templates button previews a design template with your inputs and starts the
  model from it as an undoable edit. See
  [sketch studio](docs/SKETCH_STUDIO.md#fastened-joints-and-catalog-parts).
- **Fastened joints (schema 186):** socket head cap screws through a stack
  of parts, held by nuts or tapped holes, with the screw length chosen from
  the measured stack and checked. Washers, nuts, counterbores and matching
  clearance or tap-drill holes are placed and cut, and each build lists the
  hardware. See [fastened joints](docs/FASTENED_JOINTS.md).
- **DXF export:** cutting profiles of a part's flat face, with exact lines,
  arcs, circles, ellipses and splines on OUTLINE, HOLES and BEND layers, from
  builds (`"dxf": {}`), MCP and a studio DXF button. Flat sheet-metal patterns
  include their bend lines. See [DXF export](docs/DXF_EXPORT.md).
- **Native curve validation refactor:** separate descriptor, B-spline knot and
  tangent checks preserve diagnostic precedence and accepted geometry; native
  regressions cover malformed C descriptors and failure cleanup.

- **Timeline bookmarks and branches (schema 185):** name timeline states
  and check them out; keep alternative feature continuations as branches,
  switch between them, and merge one back, with conflicts reported. Edits to
  shared features reach every branch. Available in the studio, CLI and MCP.
  See [feature history](docs/FEATURE_HISTORY.md#bookmarks-and-branches-schema-185).
- **Pattern types (schema 184):** copies along a curve (optionally turning
  with it), grid or staggered fills of a planar region with an exact edge
  margin, copies at listed offsets, and skipped copies in linear, circular
  and curve patterns. See [part patterns](docs/PART_PATTERNS.md#skipped-copies-curves-fills-and-tables-schema-184).
- **DXF import:** 2D outlines from ASCII DXF files (lines, arcs, circles,
  ellipses, bulged polylines, splines, block inserts) become sketches. Loops
  are sorted into boundaries, holes and regions, with units and layers
  handled, through the command line, MCP and the studio's New sketch. See
  [DXF import](docs/DXF_IMPORT.md).
- **Direct editing (schema 183, ABI 86):** delete, offset and move faces of
  any solid without its history, such as holes, bosses, fillets and pushed or
  pulled faces, with curved-face picking in the studio. See
  [direct editing](docs/DIRECT_EDITING.md).
- **Feature timeline (schema 182):** checkout, suppress/restore and dependency-checked
  reordering, with build-report states, guarded CLI/MCP edits and studio controls.
  See [feature history](docs/FEATURE_HISTORY.md).

- **AI design tools:** MCP now exports dimensioned drawings, evaluates supplied
  measurements, checks motion and collisions, reports mass/CG, discovers linkage
  poses and merges model snapshots. Generated schemas and complete examples
  accompany each tool; failed checks retain readable reports
  ([workflow](tools/model/MCP.md#drawing-inspection-and-mechanism-workflow)).
- **Sheet metal:** edge flanges with bend reliefs, closed and teardrop hems,
  and cutouts that run across bends, all unfolding into a flat pattern at
  the neutral factor K ([docs](docs/SHEET_METAL.md)).
- **Advanced sweeps:** twist and scale laws, guide rails and intermediate
  sections on constrained sketch paths, plus planes placed normal to a path
  ([docs](docs/ADVANCED_SWEEPS.md)).
- **Sketch studio:** draw lines, arcs, splines, conics, slots and text;
  dimension and constrain them with a live solver; then fillet, trim, offset
  and pattern ([docs](docs/SKETCH_STUDIO.md)).
- **Studio solid editing:** shells, drafts, mirrors, linear and circular
  patterns, catalog-tapped holes with cut threads, and a sheet-metal part
  editor ([docs](docs/SKETCH_STUDIO.md)).
- **Product definition:** size dimensions drawn in 3D annotation views and
  per-view part visibility.
- **Materials:** a sourced material catalog readable in expressions, with
  mass, service-temperature and beam-bending requirements
  ([docs](docs/MATERIALS.md)).
- **Standard parts:** metric socket head cap screws, nuts, washers and
  dowel pins placed from a frozen ISO catalog, with catalog dimensions in
  expressions ([docs](docs/STANDARD_PARTS.md)).
- **Checks and starting points:** exact minimum wall, draft refined on
  freeform faces, and design templates that an AI fills in and builds
  ([templates](docs/TEMPLATES.md), [requirement rules](docs/REQUIREMENTS.md)).

Next on [the roadmap](ROADMAP.md#next): drawing conventions and
manufacturing sheets from the ASME Y14 family. See the
[AI design tool roadmap](ROADMAP.md#ai-design-tool) for integration progress and
remaining priorities.

## Screenshots

Captured from [OCCT Studio](https://github.com/BenjaminGrandstaff/occt-studio) with the classic viewer at `/` and the sketch studio at `/studio`.

| | |
|---|---|
| ![Fully constrained sketch in the studio](docs/images/sketch-dimensioned.jpg) | ![Constraint suggestions on a selected line](docs/images/sketch-constraints.jpg) |
| The sketcher on [`dimensioned-plate`](tools/model/dimensioned-plate.request.json): lines with an angled corner, a notch and a hole, held by driving dimensions and constraints. The inspector shows the solver at 0 free degrees. | Selecting a line in [`sketch-diagnosis`](tools/model/sketch-diagnosis.request.json) lists the constraints on it and suggests new ones (horizontal, vertical, length, angle). The layer still has 1 free degree. |
| ![Sheet-metal tray in the viewer](docs/images/tray-viewer.jpg) | ![Sheet-metal editor in the studio](docs/images/tray-studio.jpg) |
| A sheet-metal tray: two 90° bends, edge flanges with reliefs, a teardrop hem, a closed hem, and cutouts, with measured spans. | The same part in the studio's sheet-metal editor: stock, flanges and bends, and hems are form fields; Preview checks every instance before apply. |
| ![Swept duct in the viewer](docs/images/duct-viewer.jpg) | ![Sweep path and path planes in the studio](docs/images/duct-studio.jpg) |
| An advanced sweep: a square duct that blends from an 8 mm inlet section to a 14 mm outlet section with a smooth quarter-turn twist along a line-and-arc route, all driven by family parameters. | The duct's fully constrained path sketch, with inlet and outlet section planes placed normal to the path. |
| ![Tapped block in the viewer](docs/images/tapped-viewer.jpg) | ![Hole thread editor in the studio](docs/images/tapped-studio.jpg) |
| Four M6x1 tapped holes with cut ISO thread forms, then shelled from the bottom face. | Editing a hole: catalog tap size with its tap drill, thread hand, and modeled thread length. |

## Current API

- Exact B-spline knot insertion and degree elevation coefficient transforms,
  preserving rational expressions across clamped, periodic, and non-clamped bases
- Opaque, independently owned sessions
- Integer shape handles scoped to a session
- History-preserving duplicate handles for transactional geometry reuse
- Boxes, cylinders, cones, spheres, and arbitrary planar polygon prisms
- Reusable polyline, mixed line/circular-arc, circular, and elliptical wires,
  planar faces, explicit translated closure of open planar profiles, and face
  extrusion and signed partial/full revolution
- Non-mutating translation, axis-angle rotation, and uniform scaling; rigid
  moves share geometry through locations, so placed copies stay small
- Compatibility constructors for existing natural-stone and wall-torch callers
- Circular tubes swept along arbitrary 3D polylines for rails, scrollwork, and ornament
- Multi-section solid/shell lofts and assembly compounds
- Face and shell sewing with operation history, single-shell solid
  construction, and multi-shell solids with internal voids
- Fuse, cut, and common boolean operations
- Selected-edge constant, linear, and multi-station variable-radius fillets and chamfers,
  joined offsets, and face-selected hollowing
- Shape-kind and unique-subshape traversal
- OCCT topological-identity comparison for independently owned handles
- Oriented face-normal, face-planarity, edge-length, circular-edge-radius,
  midpoint edge-curvature, deterministic sampled full-edge curvature ranges,
  exact (line, conic) or error-bounded (Bezier, B-spline) curvature extrema,
  and direct topology-adjacency queries
- Same-domain face and edge merging after booleans, with operation history
- G1-or-better tangency queries between adjacent faces, from recorded
  continuity or measured within an angular tolerance where none is recorded
- Generated, modified, and deleted operation-history queries, with explicit
  composition through intermediate operations on a new shared-geometry handle
- Tolerance-padded and exact bounds, surface area, volume, center-of-mass, and
  BREP validity inspection
- BREP persistence, STEP import/export, and configurable ASCII/binary STL export
- STEP AP242 semantic GD&T (datums, tolerances, size limits) on part faces,
  with 3D presentations in saved annotation and section views and the
  dataset's identification, revision and approvals, verified by reading the
  written file back (ABI 81)
- Per-session result validation (on by default) for booleans, fillets,
  chamfers, offsets, hollowing, sewing, and STEP and BREP import, with
  optional shape healing that carries operation history, fuzzy booleans,
  and per-call warnings. Faces with many holes use scalable checks that
  preserve `BRepCheck_Analyzer` verdicts and diagnostic statuses.
- Structured failure diagnostics: failed fillets, chamfers, offsets,
  hollows, and booleans, and results rejected by validation, report OCCT's
  own codes and names, the selected edge, face, or operand at fault, and a
  handle to the offending subshape
- Caller-owned diagnostic buffers
- Exception containment at every C entry point
- Dependency-free safe Rust wrapper

Operations that create geometry return new handles; they do not mutate their
inputs. Destroying a session releases all shapes belonging to it. In Rust,
dropping a shape handle releases it (and its operation history) through
`occt_bridge_shape_release`, which leaves the session's last error and
warnings untouched; `Session::remove` releases immediately and reports
errors.

The C ABI is a direct-modeling API. The Rust engineering layer uses these
operations to regenerate reusable part families from typed, unit-aware
parameters and dependency-ordered feature graphs. Part instances carry
machine-readable requirements and verification results, preserving why
geometry exists instead of only how it was constructed. Linked clone graphs,
sparse inherited overrides, explicit detachment, accepted-result revisions,
stale-result retention, independent axis-angle placement, linear clone
patterns, iterative stack-safe clone inheritance, parameter- or
geometry-driven counts and fitted spans,
multi-family instance graphs, explicit generation freezing, unit-aware derived scalar arithmetic
with negate, absolute, minimum, maximum, clamp, square root, power,
trigonometric, hypotenuse, interpolation, step-rounding, vector length, and
dot-product functions, derived vector
composition with add, subtract, scale, and normalize operations, dimension-safe
comparison-driven conditional scalar expressions,
pre-generation parameter constraints, constraint-solved line/arc/circle/spline sketches that
emit exact closed wires and planar faces on inline or named datum planes,
semantic face and edge selectors with persistent references that follow
topology through later features and named references declared once per
family, and
versioned JSON model documents are implemented. Feature graphs include sewing
and single- or multi-shell solid construction. Schema 69 adds saved cone/frustum
and sphere features, including apex and cylindrical limits, typed expressions
and incremental regeneration. Selectors support orientation,
adjacency, extrema, nearest-center, longest-edge, circular-radius,
curvature-radius, sampled full-edge curvature-radius range, proven-bound
curvature-radius range,
largest-planar-face, tangent-neighbor, set composition, operation-history,
and faces generated from earlier feature edges
rules. Families declare named datums; graphs record checked datum
relationships that can be solved to place free instances under finite positive
per-model linear and angular tolerances, plus configurations and materials
with mass. Full graph regeneration verifies mass ranges, datum clearances,
recorded relationship satisfaction, exact no-interference, and minimum
clearance between instance outputs, and part regeneration verifies validity,
volume, solid connectivity, minimum convex or concave radius, and sampled wall
thickness, draft, and overhang, all with required, preferred, or advisory
priority. Results carry measured values, evidence quality, and collision
witnesses; see [Requirement rules](docs/REQUIREMENTS.md). Schema v1 through
v109 documents migrate to v110 during load; unsupported
future versions are rejected.
Managed regeneration incrementally reuses unchanged outputs and
rebuilds dirty features plus their downstream dependents. Graph regeneration
runs the feature graph once per distinct resolved parameter set and places
clones that differ only in placement or assembly frame independently.
See [Roadmap](ROADMAP.md) for current status and what comes next, and
[Parametric architecture](PARAMETRIC_ARCHITECTURE.md) for the
definition/instance/clone/result model and the boundary between that layer and
the C ABI.

The sibling [`engineering-intent-language`](../engineering-intent-language)
project provides the broader serialized source model, including semantic
validation and clone inheritance resolution. The local `occt-parametric` crate
is the kernel-facing execution layer for an initial subset of that model.

## Tool integration and AI authoring

[The `occt-model` command](tools/model/README.md) builds a saved model from a
single JSON request, applies typed parameter edits, verifies requirements, and
writes an editable model, structured measurements/diagnostics, STEP/STL, and
isometric SVG previews. Complete bracket, enclosure, shaft, and mating-part
examples demonstrate the authoring and repair loop. Earlier build directories
and the source document remain intact after rejected changes.
External applications can pass JSON directly on standard input and read the
result using the [CLI integration contract](tools/model/README.md#calling-from-another-application).
[The local MCP server](tools/model/MCP.md) exposes generated schemas for all
feature operations, complete examples, build tools and readable artifact
resources to AI clients. It also exposes drawing export, measurement inspection,
motion and balance reports, linkage branch search and semantic document merge.
Read-only inspection exposes resolved parameters,
feature dependencies and semantic face/edge queries before edits. Guarded
feature edits branch from accepted snapshots, retain requirements, and publish
verified revision records without overwriting previous builds. The
[annotated viewer](tools/model/VIEWER.md) shows dimensions and constraint symbols
on sketches and 3D shapes, links controls to geometry, and displays diagnostic
failures while keeping model acceptance separate.

Sketch solver explanations are available through `SketchSolution.diagnosis` and
viewer/MCP annotations: local conflicting equation groups, redundant constraints,
and coupled free-motion directions. Try
[`sketch-diagnosis.request.json`](tools/model/sketch-diagnosis.request.json);
see [the local-analysis limits](docs/SKETCHES.md#local-solver-explanations). Schema 115
adds `acceptance: "fully_constrained"` to reject sketches with remaining local
free degrees before generating geometry. Try
[`strict-sketch-block`](tools/model/strict-sketch-block.request.json) and set
`lift` to zero to inspect a solved sketch rejected by the policy.

### Use as a backend for an AI design system

A separate AI design system can supply research, construction recipes, a
parts-and-relationships knowledge graph and optional specialist agents, then use
this engine through MCP to build and verify its designs. For example, detailed
dungeon furniture can be authored with existing sketches, solids, cuts, sweeps
and patterns when the caller supplies a complete construction plan.

The domain knowledge graph and agent harness belong in the consuming system;
this project supplies geometry, model state, native catalogs, constraints,
measurements, diagnostics and visualization. See
[the usage pattern and furniture example](docs/AI_DESIGN_SYSTEMS.md).

### Start the AI tools

Build the native bridge using [Build and test](#build-and-test), then build all
Rust commands and launch the local stdio server:

```sh
OCCT_BRIDGE_LIB_DIR="$PWD/build" LD_LIBRARY_PATH="$PWD/build" \
  cargo build --manifest-path rust/occt-parametric/Cargo.toml --bins
LD_LIBRARY_PATH="$PWD/build" python3 tools/model/mcp_server.py \
  --binary "$PWD/rust/occt-parametric/target/debug/occt-model" \
  --output-root /tmp/occt-ai-artifacts
```

Configure the AI client's stdio connection to launch that command; see
[connection details](tools/model/MCP.md#launch-and-connect). The server discovers
companion executables beside `occt-model`; use `--commands-dir` if they are
installed elsewhere. Read `occt://catalog` for the running engine's schema,
examples, available tools and missing executables. Counts come from the code.

| Task | MCP tool | Complete example |
| --- | --- | --- |
| Build folded and flat sheet metal | `occt_build` | [Hemmed tray](tools/model/hemmed-tray.request.json) |
| Build a shell with a tapped bore | `occt_build` | [Tapped shell](tools/model/tapped-shell.request.json) |
| Export dimensioned SVG/DXF drawings | `occt_export_drawings` | [Drawing sheet](tools/model/drawing-sheet.request.json) |
| Check supplied measurements | `occt_inspection_report` | [Measured sheet](tools/model/measured-sheet.request.json) |
| Check travel and continuous collisions | `occt_motion_study` | [Slider clearance](tools/model/slider-clearance.request.json) |
| Measure mass, inertia and geometric CG | `occt_balance_report` | [Block balance](tools/model/block-balance.request.json) |
| Discover alternative linkage poses | `occt_joint_branches` | [Linkage branches](tools/model/linkage-branches.request.json) |
| Merge independent model edits | `occt_merge_documents` | [Merged block](tools/model/merged-block.request.json) |

Retrieve an example with `occt_get_example` and pass it to the matching tool.
Design commands return reports and `occt://analysis/...` artifact URIs. Failed
measurement checks, collisions and merge conflicts retain their reports for
inspection. Build merged or branch models separately to verify geometry and
requirements before accepting them. The tapped-shell example uses a cosmetic
thread declaration; dimensions, densities and bend allowances in examples are
explicit demonstration assumptions. See the [full workflow and limits](tools/model/MCP.md#drawing-inspection-and-mechanism-workflow).

## Repository layout

- [`include/occt_bridge.h`](include/occt_bridge.h): stable C ABI contract.
- [`docs/`](docs/README.md): one page per modeling capability (API, schema,
  limits, and examples); [`ROADMAP.md`](ROADMAP.md) and
  [`PARAMETRIC_ARCHITECTURE.md`](PARAMETRIC_ARCHITECTURE.md) cover the whole project.
- [`src/`](src): the C ABI implementation, one file per area:
  - [`session.cpp`](src/session.cpp): sessions, last error, warnings,
    diagnostics, options, and handle removal.
  - [`primitives.cpp`](src/primitives.cpp): boxes, cylinders, cones, and spheres.
  - [`wires.cpp`](src/wires.cpp): polyline, segment, curve, circle, and
    ellipse wires.
  - [`construction.cpp`](src/construction.cpp): faces, prisms, revolutions,
    tubes, lofts, and compounds.
  - [`open_profile.cpp`](src/open_profile.cpp): translated open-chain closure.
  - [`rib_support.cpp`](src/rib_support.cpp): bounded uniform first-contact closure.
  - [`recipes.cpp`](src/recipes.cpp): the faceted stone and wall torch.
  - [`solids.cpp`](src/solids.cpp): sewing and solid construction.
  - [`operations.cpp`](src/operations.cpp): booleans, same-domain
    unification, and transforms, with failure diagnostics.
  - [`edge_treatments.cpp`](src/edge_treatments.cpp): fillets, variable
    fillets, and chamfers, with per-contour failure isolation.
  - [`draft.cpp`](src/draft.cpp) and [`offsets.cpp`](src/offsets.cpp): draft
    angles, skin offsets, and hollowing.
  - [`inspection.cpp`](src/inspection.cpp): topology, adjacency, identity,
    operation history, and validity.
  - [`geometry_queries.cpp`](src/geometry_queries.cpp): bounds, areas,
    volumes, centroids, face normals, edge lengths and radii, and tangency.
  - [`mesh.cpp`](src/mesh.cpp): source-preserving surface tessellation and
    indexed topology matching for tagged mesh exports.
  - [`curvature.cpp`](src/curvature.cpp): curvature sampling and exact or
    error-bounded extrema.
  - [`exchange.cpp`](src/exchange.cpp): BREP, STEP, and STL.
  - [`core.cpp`](src/core.cpp) and
    [`bridge_internal.hpp`](src/bridge_internal.hpp): helpers shared by the
    entry points (failure reporting, result storage with history, validation,
    healing, and diagnostics).
  - [`shape_validator.cpp`](src/shape_validator.cpp): BRepCheck validation
    that scales to faces with many holes.
- [`rust/occt-types`](rust/occt-types): plain value types (vectors, shape
  types, history relations, curve segments, diagnostics and errors) shared by
  the Rust crates, with no native dependency.
- [`rust/occt-bridge`](rust/occt-bridge): safe Rust wrapper with session-owned,
  generation-checked shape handles; re-exports `occt-types`.
- [`rust/occt-parametric-core`](rust/occt-parametric-core): the kernel-free
  part of the engineering layer: model definitions and documents, units and
  expressions, sketch definitions and validation, placement and assembly
  solving, document diff/merge and change impact, drawing, GD&T and
  parts-list data, hole catalogs and model validation. It builds and tests
  without OpenCASCADE, for tools that describe, edit or check models.
- [`rust/occt-parametric`](rust/occt-parametric): regenerates core models with
  OpenCASCADE and re-exports the core API unchanged: typed parameters, families,
  instances, linked clones and patterns, placement, managed/frozen revisions,
  incremental feature rebuilding, derived expressions and constraints, feature
  graphs, named results, requirement verification and semantic face/edge
  selection, plus versioned JSON persistence and migration.
- [`tests/c_api_test.c`](tests/c_api_test.c): end-to-end C ABI conformance test.
- [`tests/fixtures/curvature_edges.brep`](tests/fixtures/curvature_edges.brep): Bezier,
  rational and multi-span B-spline, conic, and straight edges with known
  curvature, regenerated by `generate_curvature_fixtures.cpp` in the same folder.

## Build and test

```bash
cmake -S . -B build -DCMAKE_BUILD_TYPE=RelWithDebInfo
cmake --build build
ctest --test-dir build --output-on-failure

cargo test --manifest-path rust/occt-types/Cargo.toml
cargo test --manifest-path rust/occt-parametric-core/Cargo.toml

LD_LIBRARY_PATH="$PWD/build" \
  cargo test --manifest-path rust/occt-bridge/Cargo.toml

LD_LIBRARY_PATH="$PWD/build" \
  cargo test --manifest-path rust/occt-parametric/Cargo.toml
```

The project currently requires OCCT 7.9 or newer. Fedora's Open Cascade CMake
package is discovered automatically. FreeType and fontconfig development
packages are also required (`freetype-devel` and `fontconfig-devel` on Fedora).
Install `liberation-sans-fonts` to build the engraved-nameplate example.

C and C++ static analysis runs clang-tidy (configured by
[`.clang-tidy`](.clang-tidy)) and cppcheck inside a podman container, so no
host packages are needed. The cppcheck configuration expands OCCT’s `Handle(Class)`
macro to its native smart-pointer type. The runner exits non-zero on any finding;
known remaining findings are tracked in the [roadmap quality table](ROADMAP.md#current-status):

```bash
tools/cpp-lint/run.sh
```

C and C++ formatting is configured by [`.clang-format`](.clang-format). The
existing sources are formatted by hand, so format only the lines you change
with `git clang-format`, not whole files.

Coverage uses LLVM source-based instrumentation for both languages in the
same kind of container. The C API test and every Rust suite run against the
instrumented library, and the merged result is printed as a summary and
written to `build/coverage/html/index.html` and `build/coverage/lcov.info`:

```bash
tools/coverage/run.sh
```

Coverage excludes the C test files and Rust test source files under `tests/`
or named `tests.rs`. Inline `#[cfg(test)]` modules in other source files remain
in the file-based totals. Instrumented Rust tests run serially to avoid competing
with each other's timing assertions; their original time limits remain enabled.
This report does not include Rust branch coverage.

The scale benchmark suite enforces the roadmap's scaling requirement. It
builds an optimized copy of the library in `build/bench`, runs every case at
the target sizes (10,000-member patterns, deep clone chains, 1,000-part solver
stacks and grids, repeated regeneration, validation chains, and many-hole
faces), and fails when a required case misses its time budget or correctness
check. The current suite has 68 passing Rust cases, including single-leaf and
memoized all-node resolution of a 20,000-link clone chain and a 50-part stack
1 km from the origin solved at a 1e-8 mm model tolerance, plus 10,000 checked
datum-clearance requirements, 10,000 small constrained-sketch solves,
10,000 arc/tangent sketch solves, 10,000 datum-linked sketch-wire features,
build/edit cases for 1,000 extrude, 1,000 revolve, and 100 each of plain hole,
counterbore, countersink, and thread-recorded hole features,
100,000 checked metric clearance-catalog lookups, 100,000 Carr Lane tap and
socket-head lookups, 1,000 folded sheet-metal brackets with linked blanks, 1,000 draft, 1,000 one-sided
rib, 1,000 centered rib, and 1,000 variable-radius fillet features, and
individual sparse sketches with 10,000 independent or 1,000 connected lines:

```bash
tools/bench/run.sh
```

SonarQube analysis converts the merged LCOV report to Sonar's generic coverage
format, runs the containerized scanner, waits for the quality gate, and fails
on a failed gate or any open issue:

```bash
SONAR_TOKEN=... tools/sonar/run.sh
```

Set `SONAR_HOST_URL` when the server is not at `http://127.0.0.1:9000`. A token
may instead be read from `SONAR_TOKEN_FILE`; local automation can provide
`SONAR_ADMIN_AUTH=user:password` to create and revoke a temporary analysis
token. Pass `--no-coverage` to reuse an existing `build/coverage/lcov.info`.
By default, the token file is
`${XDG_CONFIG_HOME:-$HOME/.config}/opencascade-c-bridge/sonar-token`.
The script checks server readiness and authentication before generating
coverage. For the default local URL, it starts an existing `sonarqube-local`
container if needed and waits for startup; set `SONAR_CONTAINER` to use another
existing local container. Scanner scratch files stay inside the temporary
scanner container.
Rust unit-test modules are indexed as tests rather than production sources.
SonarQube Community Build indexes the Rust sources but not C/C++; the generic
report still contains both languages, so editions with the CFamily analyzer
can import the C/C++ records as well.

Application-specific recipes can use the generic primitives from the bridge.
The existing stone and torch C entry points continue to support legacy callers.

The engineering-model layer is split in two. [`occt-parametric-core`](rust/occt-parametric-core)
holds everything that does not need the geometry kernel and depends only on
`occt-types`, serde and schemars; [`occt-parametric`](rust/occt-parametric)
adds kernel regeneration (features, sketch solving and profiles, selection,
meshes, drawings, motion and collisions) and re-exports the core API, so
existing code keeps using one crate. Kernel operations on core types, such as
`PartInstance::regenerate` or `SketchDefinition::solve`, are extension traits:
`use occt_parametric::*` brings them into scope, or import
`occt_parametric::prelude::*` alongside explicit imports. Together they
provide the first local engineering-model layer: typed unit-aware parameters, versioned families,
instances with overrides and provenance, dependency-ordered feature graphs,
named results, linked clone inheritance, accepted and stale regeneration
states, axis-angle placement, nested assembly frames, linear and circular
patterns placed relative to those frames with editable rules and counts,
span- and sweep-fitting constraints, per-member placement overrides, and
member suppression, frozen accepted generations, and
required/preferred/advisory verification. Derived scalar parameters support
dimension-checked arithmetic and dependency-cycle diagnostics; hard parameter
constraints reject invalid instances before geometry is created.
Fillet, chamfer, and hollow features select edges or faces by bounded
nearest-center, coordinate-extremum, oriented-normal, edge-adjacency,
longest-edge, circular-radius, midpoint curvature-radius, sampled full-edge
curvature-radius range, proven-bound curvature-radius range, largest-planar-area, and tangent-neighbor rules,
including multi-edge matches, and can follow selections through generated or
modified operation history. Edge and face rules compose recursively through
topological union, intersection, and difference. Missing, out-of-range, or
disallowed tied matches fail regeneration with diagnostics instead of silently
selecting a topological index.
Managed instances compare deterministic feature signatures, reuse unchanged
outputs through history-preserving duplicate handles, and rebuild every dirty
feature and downstream dependency. Each accepted result reports which named
outputs were rebuilt or reused. Failed incremental attempts release all new
handles and retain the prior accepted generation.

`ModelDocument` persists the family definition, requirements, instance and
clone identities, sparse overrides, placements, assembly frames, pattern rules, provenance, and
regeneration audit records. Schema 43 adds explicit revision history and the
API reports resolved instance/feature change impact. The `occt-document-merge`
binary supplies a semantic Git merge driver. See [Model history](docs/MODEL_HISTORY.md)
and [Document comparisons](docs/DOCUMENT_DIFF.md). Schema 42 adds regenerated orthographic, section,
and detail drawings, datum dimensions, parameter notes, and metadata title blocks
exported as SVG or DXF. Optional exact geometry export preserves standard curves
and detail trims in DXF, with exact SVG curves where representable and
error-controlled SVG approximation otherwise. See [Drawings](docs/DRAWINGS.md) for
the API and export limits. Schema 69 adds per-view material hatch families,
including inherited assignments, paired lines, crosshatching and suppression.
Schema 71 adds drawing surface texture requirements (ASME B46.1 roughness
limits, sampling length, waviness, lay, material removal and method) drawn with
the Y14.36 symbol, and checks measured roughness readings in inspection
reports; schema 155 adds the ISO 4288 16% rule and computes readings from
stylus profiles by the Gaussian filter. Textures may govern persistent
faces, with leaders landing on them; see [Drawings](docs/DRAWINGS.md#surface-texture-schema-71). Schema 68 evaluates measured points against drawing GD&T: fitted datum
simulators (planes, slot/tab width center planes, and cylindrical datum features of size since schema 135), flatness, circularity, cylindricity,
orientation zones, datum simulators at any basic angles, circular and total runout, common datums A-B with simultaneous axis simulators (schema 136), composite position over n× patterns (schema 138; any number of segments since schema 141), projected tolerance zones Ⓟ and tangent planes Ⓣ (schema 142), free state, statistical, continuous feature, dynamic profile and translation modifiers (schema 143), surface profile against measured nominals with Ⓤ zones and composite profile (schema 139), with nominals projected onto the model's own faces (schema 140), profile of a line by view sections, conical runout, guarded decision rules for supplied or simulated measurement uncertainty, and position with MMC/LMC bonus and MMB/LMB datum shift, including width and rotational shift from slot and tab datums and position from a primary datum axis, parallel or at an angle to it, clocked by a plane, width, hole or pin or free to turn, with axis shift, tilt and clocking rotation (also from a common axis A-B), and rotational shift from a tertiary hole or pin (schema 137), from
stated size limits (`DrawingSizeLimits`, also used for bonus arithmetic and
supplied-axis position checks). Dimensional measurements are checked against
saved tolerances, and the `occt-inspection-report` command writes a JSON report
covering dimensions, supplied-axis positions and measured points; see
[Drawings](docs/DRAWINGS.md). Schema 63 adds two-row composite controls, reusable named datum-reference frames
and nominal planar 3-2-1 coordinates. Schema 62 adds datum-feature symbols and structured GD&T feature-control frames
with ordered datum references and material modifiers. Schema 61 adds ANSI/ISO paper presets, structured title blocks, sheet numbering
and first-/third-angle projection symbols; schema 134 adds referenced lettering heights, ISO 5457 or explicit
reference zones with zone lookup, and Y14.2M thick/thin line weights
([sheet conventions](docs/DRAWINGS.md#sheet-conventions-schema-134)). Schema 60 adds configurable automatic section hatching, preserving holes and
disconnected material regions in SVG/DXF. Schema 59 adds datum-linked center marks, centerlines and section cutting-plane
indicators in saved drawings and SVG/DXF exports. Schema 58 adds manufacturing dimension types, unit-aware tolerances, basic/reference
notation and live hole callouts; see [Drawings](docs/DRAWINGS.md). Schema 57 combines the newer geometry and reference features with planar slice
drawings and assembly motion workflows. GD&T attachments may name the persistent faces they annotate
(schema 144); `export_step_pmi` and the `occt-model` request field `step_pmi`
then write the drawing's GD&T as verified AP242 PMI on those faces; see
[Semantic PMI](docs/DRAWINGS.md#semantic-pmi-on-persistent-faces-schema-144-abi-70).
Schema 145 adds annotation views, which export as AP242 saved views of the
annotations drawn in 3D, schema 150 lets them be section or clipped
views, and schema 151 adds dataset identification and authority
([dataset](docs/DRAWINGS.md#dataset-identification-and-authority-schema-151-abi-76)); see
[Annotation views](docs/DRAWINGS.md#annotation-views-schema-145-abi-71).

Continuous joint path checks handle translations, unwrapped rotations, and
nested frames, catching collisions between samples and reporting unresolved
intervals explicitly. See [Assembly motion](docs/ASSEMBLY_MOTION.md)
for the supported joint paths and numeric limits. Closed-linkage solving adjusts
selected joint coordinates while keeping driven coordinates fixed and enforcing
travel limits; unsuccessful solves preserve the accepted pose. Closed motion
studies continue those solves across driven samples before generating shared
geometry and checking sampled collisions.

`InstanceGraph::export_draw_view` writes a model's exact B-rep parts and a script that
opens them, named and colored, in OCCT's DRAW viewer (`DRAWEXE -i -f view.tcl`).
The `occt-view MODEL.json` command does this for a saved model document and starts
the viewer, and `--watch` reloads it on every save; see
[Model viewer](tools/view/README.md). `occt-view MODEL.json --serve` shows it in a
browser page that also edits and saves family parameters, per-instance
overrides, and guarded sketch drafts. `set_material_appearance`
sets the colors it shows.
ABI 44 writes assembly frames as nested STEP sub-assemblies (joint motion
included) with per-face colors, adds a lenient batch subshape lookup, and
fixes component names on shared parts placed at the origin. Schema 64 adds
family feature colors, carried to faces through later features.
ABI 43 adds exact per-face pull ranges, so `DraftAngle` requirements are exact
on analytic faces. ABI 42 merges the same-domain faces and edges booleans leave split, with
history, and schema 56 adds the `Unify` feature. ABI 41 measures face tangency where booleans record no continuity, and schema 55
lets `TangentTo` face selectors use it. ABI 40 adds structured STEP assembly export (named components, shared parts,
and colors) used by `InstanceGraph::export_step`. ABI 39 adds profile sweeps along paths, and schema 52 the `Sweep` feature.
ABI 38 adds wires mixing lines, arcs, and interpolated splines with end
tangents, and schema 51 adds spline sketch entities. ABI 37 adds spline-section lofts and adaptive volume integration for freeform
faces, and schema 49 adds parameter-placed `Loft` features. ABI 36 adds signed per-face radius bounds and per-edge concavity for
minimum-radius requirements. ABI 35 adds bounded surface tessellation and
indexed topology matching. Schema 44
adds tagged FEA hand-off, material-aware glTF scenes, and wall, draft,
and printing-overhang checks. See [Mesh hand-off](docs/MESH_HANDOFF.md) for APIs,
units, external tetrahedral meshing, and screening limits. Schema 45 adds
folded sheet-metal strips with exact circular bends and linked flat patterns
using an explicit neutral factor, with flat-pattern drawings for SVG and DXF;
schema 160 adds circle, rectangle and slot cutouts through flanges, cut
alike in the folded sheet and its blank, and schema 161 adds bend tables
of measured allowances or deductions in place of the neutral factor, and
schema 162 adds open and rolled hems at either end, schema 176 adds edge flanges on either width edge with bend reliefs and tabbed blanks, schema 177 adds closed and teardrop hems, and schema 178 lets cutouts cross bends; see [Sheet metal](docs/SHEET_METAL.md). It also adds frozen Carr Lane V1 tap-drill
and socket-head counterbore catalogs in metric and inch sizes; see
[Hole-size catalog](docs/HOLE_SIZE_CATALOG.md). Schema 163 adds ISO 286
tolerance classes (H6–H13 and h6–h13, to 500 mm) on drawing dimensions and
hole callouts, which set the limits that measured sizes are judged by.
Schema 164 adds the booklet's optional 60° countersink relief under socket
heads, as a catalog dimension and a counterbore option.

[OCCT Studio](https://github.com/BenjaminGrandstaff/occt-studio) provides the sketch studio at `/studio`: every sketch is
drawn on its plane in the 3D view as a layer; a side palette of icon tools
draws every sketch shape with snapping that adds the obvious constraints;
selections offer the constraints they can take, and Delete removes them with
what depends on them; Fillet, Chamfer, Extend, Trim, Split and Offset edit the outline by clicking; Mirror, Linear and Circular pattern it; labels are laid out without overlaps; and New plane builds parametric datum planes from base planes,
picked faces or points, to sketch on. See
[Sketch studio](docs/SKETCH_STUDIO.md).

ABI 34 adds exact hidden-line projection, plane clipping, edge sampling, and
bulk subshape traversal. Schema 41 adds driven frame joints with limits and
the API supports exact interference/clearance checks and sampled motion with
shared local geometry. See [Assembly motion](docs/ASSEMBLY_MOTION.md) for coordinate
conventions, complexity, and sampled-motion limits. ABI 33 exposes BREP
distance/witness points, non-destructive overlap volume, and adaptive solid
center/inertia measurements. Schema 40 adds interior variable-fillet radius
stations and explicit spine control; laws use smooth interpolation and can
overshoot their samples. Earlier documents default to the existing linear law.

The [mass and balance command](tools/balance-report/README.md) reports selected
component and per-material mass, central inertia, and CG relative to an explicit
chord or a station-derived wing MAC. It retains current assembly poses and
uses supplied material densities, with no ABI or model schema change.

Schema 38 adds `SketchOpenWire` and
`Rib.profile_mode: RibProfileMode`, defaulting earlier ribs to `Closed`.
`OpenStrip { offset }` closes an open line/arc chain with a translated reversed
copy and straight endpoint bridges. The length-valued offset must define a
simple planar region; the rib's thickness direction must be normal to that
region. ABI 31 exposes `Session::create_open_profile_face` for this construction.
Schema 39 adds `OpenToNext { direction, maximum_length }` and ABI 32 adds
`Session::create_open_profile_face_to_next`. A straight open chain advances
perpendicularly along a dimensionless direction, stopping at its first body
contact within a positive length-valued reach. The whole translated chain must
meet that first contact; partial supports, profiles already touching/inside the
body, and unsupported or nonuniform profiles fail. Contact is found from exact
kernel intersections, including tangencies and the exact reach boundary.
Support search uses the profile plane before applying normal thickness.
More general support-following ribs remain planned.
Schema 36 adds `Rib.thickness_mode`, using
`RibThicknessMode::{OneSided, Centered}`. Existing documents default to
`OneSided`; centered ribs place half the total positive thickness on each
side of the profile plane. Reversing the required nonzero normal direction
leaves a centered rib's geometry unchanged. ABI 30 composes the original
profile-edge history through extrusion, centered placement, and fusion.
Schema 37 adds `FaceSelector::GeneratedFromEdges { source_feature, source }`
to select surviving faces generated from an earlier feature's edges for
downstream operations. Both inputs and their original histories remain intact;
body history, validation, incremental reuse, and failed-edit rollback are
retained. Fully contained walls are rejected using a small operand-relative
volume margin so floating-point roundoff is not accepted as added material.
Schema 35 adds
`VariableFillet { input, edges, start_radius, end_radius }`, using ABI 29's
`occt_bridge_variable_fillet` and safe `Session::variable_fillet`. Semantic
selectors choose open tangent contours; positive length-valued radii vary
linearly from OCCT's first spine vertex to its last. The spine direction is
defined by OCCT rather than the selected edge's orientation. One law applies
to the whole contour, including tangent neighbors, even if several of its
edges are selected. Duplicate edges and closed contours are rejected.
The parametric input and result must each contain one valid solid with
positive result volume. Inputs remain unchanged; validation, healing,
operation history, failure diagnostics, incremental reuse, and failed-edit
rollback follow the existing fillet path. Fillet and chamfer builds are
serialized across sessions to prevent observed concurrent OCCT 7.9 variable
blend failures. Arbitrary multi-station laws, per-contour radius pairs in
one feature, and explicit spine-direction control remain future work.
Earlier documents retain their existing constant-radius fillets.
Schema 34 adds
`Rib { input, profile, thickness, direction }`: a bounded reinforcement made
by extruding a closed planar face/wire normally and fusing it into one body.
Thickness is a positive length; direction is a nonzero scalar vector,
normalized and required to be normal to the profile plane. Its sign chooses
the side of the profile. The result must add material and contain one valid
solid; disconnected, edge-only, and fully contained walls fail. Body/profile
references and parameter edits participate in incremental regeneration.
Body and composed profile history are retained and temporary faces/walls are
released. Schema 38 adds the bounded open-sketch mode described above;
uniform extend-to-next landed in schema 39; general support-following ribs
remain planned. The original schema
34 feature did not change ABI 28; older features remain unchanged.
Schema 33 adds `Draft` operations with semantic
face selectors, a length-valued neutral-plane origin, dimensionless nonzero
neutral normal and pull direction, and signed scalar radians with
`0 < abs(angle) < pi/2`. Faces must be planar, cylindrical, or conical;
OCCT may propagate the taper to tangential neighbors. Positive angles remove
material on the pull side of the neutral plane; negative angles add it.
The input remains unchanged, modified topology history is retained, and failed
edits preserve the previous generation. Draft failures expose OCCT status
and problematic subshapes. This uses ABI 28's `occt_bridge_draft` and safe
`Session::draft` with `DraftOptions`. Topology-changing drafts and unsupported
surfaces are outside the supported scope. Older documents keep their features.
Schema 32 adds `ScalarExpr::Iso273ClearanceV1`,
a frozen metric clearance-hole diameter lookup with a length-valued nominal
fastener diameter and `ClearanceSeries::{Fine, Medium, Coarse}`. It works
directly in a hole's diameter or in derived parameters, preserves dependency
tracking, and rejects unsupported sizes rather than rounding or interpolating.
The public `iso273_clearance_v1` helper returns a millimeter `Quantity`.
See [Hole-size catalog](docs/HOLE_SIZE_CATALOG.md) for source data, supported sizes,
an example, and limitations. Older documents retain their existing expressions.
Schema 31 adds optional `Hole.thread` metadata
(`Option<Box<ThreadSpecification>>` in Rust). A thread record stores a nonblank
caller-supplied designation, length-valued nominal diameter and positive pitch,
and right/left handedness. Nominal diameter must exceed the explicit bore
diameter. Without `modeled` this records internal-thread intent only: no
helix is generated, no tap drill is inferred, and no standard, tolerance
class, engagement length, or machinability is verified. Schema 113 adds
`modeled`, which also cuts the thread; see
[tapped holes](docs/HOLES.md#modeled-tapped-holes-schema-113). Thread parameter and record edits invalidate the
hole and downstream features, even though the cylindrical geometry is unchanged.
Older documents default to no thread record; that schema addition did not change the ABI.
Schema 30 adds the optional `Hole.finish`, defaulting
to `HoleFinish::Plain` when absent in older documents.
`HoleFinish::Counterbore { diameter, depth }` makes a cylindrical entry recess;
`HoleFinish::Countersink { diameter, angle_radians }` makes a conical recess
using its included angle (scalar radians, strictly between zero and pi).
Both start at the supplied hole position along the axis, require a diameter
larger than the bore, and must be shallower than a blind bore. Countersink depth
is `(entry_radius - bore_radius) / tan(angle_radians / 2)`.
The caller supplies the entry position; no surface is inferred.
Schema 164 adds an optional counterbore `relief` diameter: a 60° countersink at
the counterbore's floor, narrowing into the bore, that clears the fillet under
a socket head. The Carr Lane catalog supplies it as
`SocketHeadDimension::CountersinkRelief`.
Schema 29 adds `Hole` operations referencing a
named one-solid input. Position and diameter are length-valued; the nonzero
axis is dimensionless and normalized. `HoleExtent::Blind { depth }` cuts a
flat-bottom bore for a positive length-valued depth from the supplied position
along the axis (it does not guarantee a remaining floor).
`HoleExtent::ThroughAll` spans the input bounds in both directions along the
axis line, without a guessed cutting depth. Cuts must remove material and leave
one valid solid with positive volume. Parameter edits rebuild dependent
features, operation history is retained, and temporary tools are released.
Older documents migrate without changing their existing features; that schema
addition did not change the ABI. Schema 45 adds tap-drill, inch, and
socket-head recess catalogs.
Schema 28 adds `Extrude` and `Revolve` operations
from named planar face or closed-wire outputs. Extrusion uses a length-valued
displacement vector (including oblique and negative directions); revolution
uses a length-valued origin, a dimensionless nonzero axis, and a signed scalar
angle in radians with `0 < abs(angle) <= 2*pi`. Both require valid profiles and
produce valid solids with positive volume. Wire inputs use a temporary face,
released after sweeping. Parameter edits reuse unchanged profiles and rebuild
the swept solids; generated topology history remains available to selectors.
Schema 27 adds `SketchWire` feature outputs and
optional sketch `datum_plane` references to family plane datums. A linked sketch
uses the datum's origin and normal with its own perpendicular x-axis; the
y-axis is normal cross x. Datum expressions and edits drive incremental
regeneration. Older sketches keep their inline planes. Schema 165 adds
constructed datum planes: offset or angled from a base plane, on a face,
midway between two faces, or through three points, each fully defined by
its references and parameters and following them on every regeneration
([Datum planes](docs/DATUM_PLANES.md)). Schema 166 adds datum targets:
points, lines and areas that establish a drawing's planar datums, drawn
with their symbols and used alone in measured inspection
([Datum targets](docs/DRAWINGS.md#datum-targets-schema-166)). Schema 167
adds the separate requirement (SEP REQT), which keeps a position control or
its pattern out of the shared datum shift. Schema 168 adds short-wave (λs)
filtering of raw stylus traces and waviness checks for surface textures.
Schema 26 adds exact circle/arc sketch entities,
implicit equal arc radii, tangent constraints at shared contact points, and
explicit ordered profiles with construction geometry. Schema 25 line sketches
load with empty curve/profile arrays. Sketches emit exact closed wires or planar faces.
Schema 24 persists assembly mass, datum-clearance,
and relationship-satisfaction requirements. Schema 23 persists per-model linear
(millimeter) and angular (radian) relationship tolerances; new graphs and older
documents default to 1e-6 mm and 1e-9 rad. Generated OCCT handles and BREPs are deliberately
excluded: loading a document reconstructs a validated `InstanceGraph`, which
then regenerates fresh session-owned geometry.

## Use the packaged library

On each push to `main`, Jenkins packages the C library, headers, CMake files,
and the `occt-model` executable. It tests both the extracted CMake package
and the CLI, then publishes the archive to the Maven repository set up by
k3s-jenkins.

| Commit | Stored as |
|---|---|
| Tagged `v0.1.0` | `0.1.0` in `releases`; never replaced |
| Any other | `0.1.0-SNAPSHOT` in `snapshots`; replaced by each build |

To release, push the commit and its tag together, because Jenkins builds a commit only
once. The tag must match `VERSION` in `CMakeLists.txt`; raise that afterwards:

```bash
git tag -a v0.1.0 -m "Release 0.1.0"
git push origin main v0.1.0
```

Another CMake project can consume the same archive from GitHub Releases.

```cmake
set(BINARIES "https://github.com/BenjaminGrandstaff/opencascade-c-bridge/releases/download")

include(FetchContent)
FetchContent_Declare(
    occt_bridge
    URL ${BINARIES}/v0.1.0/opencascade-c-bridge-0.1.0-fc44-x86_64.tar.gz
    URL_HASH SHA256=...   # use the first field from the .sha256 asset
)
FetchContent_MakeAvailable(occt_bridge)
find_package(OpenCascadeCBridge 0.1 REQUIRED PATHS ${occt_bridge_SOURCE_DIR} NO_DEFAULT_PATH)
target_link_libraries(my_app PRIVATE OpenCascadeCBridge::occt_bridge)
```

The package works on Fedora 44 for x86_64 and does not contain OCCT itself. Install the
libraries it needs with:

```bash
sudo dnf install opencascade-foundation opencascade-modeling opencascade-ocaf \
  opencascade-visualization opencascade-draw freetype fontconfig liberation-sans-fonts
```

### Use the packaged model CLI

Download the archive and SHA-256 checksum for Fedora 44 x86-64 from the
[v0.1.0 GitHub release](https://github.com/BenjaminGrandstaff/opencascade-c-bridge/releases/tag/v0.1.0).
The executable loads the bundled bridge library relative to its own
location. With the OCCT runtime libraries installed, it needs neither Cargo
nor a separate library path.

```sh
release=https://github.com/BenjaminGrandstaff/opencascade-c-bridge/releases/download/v0.1.0
archive=opencascade-c-bridge-0.1.0-fc44-x86_64.tar.gz
curl -fLO "$release/$archive"
curl -fLO "$release/$archive.sha256"
sha256sum -c "$archive.sha256"
tar -xzf "$archive"
./opencascade-c-bridge/bin/occt-model --capabilities
./opencascade-c-bridge/bin/occt-model - new-build < request.json
```

Use the [bracket request](tools/model/bracket.request.json) as a complete
example. The [CLI integration contract](tools/model/README.md#calling-from-another-application)
describes request schemas, reports, and artifact paths.

## Parametric example

```rust
use occt_parametric::{
    BoxOperation, Dimension, FamilyDefinition, FeatureDefinition, FeatureOperation,
    LengthUnit, ParameterDefinition, ParameterType, ParameterValue,
    PartInstance, VectorExpr, VectorQuantity,
};
use occt_bridge::Session;
use std::collections::HashMap;

let family = FamilyDefinition {
    id: "Block".into(),
    version: 1,
    parameters: vec![ParameterDefinition {
        id: "size".into(),
        parameter_type: ParameterType::Vector(Dimension::Length),
        default: ParameterValue::Vector(VectorQuantity::lengths(
            10.0, 20.0, 30.0, LengthUnit::Millimeter,
        )),
        minimum: None,
        maximum: None,
    }],
    derived_parameters: vec![],
    derived_vector_parameters: vec![],
    constraints: vec![],
    features: vec![FeatureDefinition {
        id: "body".into(),
        operation: FeatureOperation::Box(BoxOperation {
            origin: VectorExpr::Literal(VectorQuantity::lengths(
                0.0, 0.0, 0.0, LengthUnit::Millimeter,
            )),
            size: VectorExpr::Parameter("size".into()),
        }),
    }],
    requirements: vec![],
};
let instance = PartInstance {
    id: "block-01".into(),
    definition: &family,
    overrides: HashMap::new(),
    provenance: "user".into(),
};
let session = Session::new()?;
let result = instance.regenerate(&session)?;
let body = result.shape("body").expect("named output");
assert!(session.is_valid(body)?);
```

## C example

```c
occt_bridge_session_t *session = NULL;
occt_bridge_session_create(OCCT_BRIDGE_ABI_VERSION, &session);

occt_bridge_shape_id_t box;
occt_bridge_create_box(
    session,
    (occt_bridge_vec3_t){0, 0, 0},
    (occt_bridge_vec3_t){100, 100, 10},
    &box
);

occt_bridge_brep_save(session, box, "floor.brep");
occt_bridge_step_save(session, box, "floor.step");
occt_bridge_session_destroy(session);
```

## Rust example

```rust
use occt_bridge::{Session, StlOptions, Vec3};

let session = Session::new()?;
let floor = session.create_box(
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(400.0, 400.0, 10.0),
)?;
session.save_brep(&floor, "floor.brep")?;
session.save_step(&floor, "floor.step")?;
session.save_stl(&floor, "floor.stl", StlOptions::default())?;
```

## Scope

This repository is organized around the Open Cascade boundary and its first
dependency-free Rust layers:

- the C++ implementation that owns and operates on OCCT objects;
- the stable C ABI used by other languages;
- the dependency-free safe Rust wrapper for that ABI;
- the unit-aware parametric family and verification model, split into a
  kernel-free core and its OpenCASCADE regeneration;
- focused C and Rust tests of each layer.

It is not a scene language, asset library, renderer, VTT integration, finite
element package, or image-reconstruction application. Those systems should
depend on this bridge rather than being implemented inside it.

## Possible higher-level uses

A higher-level application can use the wrapper to build parametric engineering
assemblies, architectural models, procedural environments, game maps, or assets
reconstructed from reference images. It can also add JSON/YAML schemas, tool
calls, materials, scene graphs, instancing, mesh generation, simulation inputs,
and renderer-specific exports without exposing OCCT C++ types across the ABI.

Experimental examples of those possibilities live in the sibling
[`occt-scene-recipes`](../occt-scene-recipes) project. They are intentionally
not part of this wrapper's API or compatibility contract.

General SVG/DXF drawing batches and 1:1 planar cutting templates are available
through [the drawing-export command](tools/drawing-export/README.md).

Alternative closed-linkage poses can be discovered and exported as reloadable
models with [the joint-branches command](tools/joint-branches/README.md).

The [editable model studio](tools/view/README.md) now includes selectable sketch
and solid annotations, linked dimension editing, regenerated constraint results
and rejected-edit diagnostic previews in the same workspace.

[Sketch capabilities](docs/SKETCHES.md) now include ellipses, angle/radius/diameter,
symmetry and point-on-curve constraints, with saved native trim/extend/offset
profiles (ABI 47, model schema 72).


[Extrusion end conditions](docs/EXTRUSIONS.md) support symmetric total length,
up to a selected face, and up to the next complete face limit, including
inclined and curved surfaces. Target
geometry participates in regeneration; the viewer shows the actual length.
The native ABI is 68; model schema is 133. Native surface-ray witnesses measure
viewer extents on nonuniform caps.


[Blind drill-point holes](docs/HOLES.md) add configurable conical bottoms, native tip
containment checks, full-diameter depth callouts and linked viewer dimensions.
The current model schema is 133 and native ABI is 68.


[Geometry-driven holes](docs/HOLES.md) stop at a selected or next covering input
face, including inclined and curved exits. Native witnesses provide measured
viewer depths; input and selector edits regenerate the cut. Schema 76 adds the
end conditions without changing ABI 48.


[Constrained lofts](docs/LOFTS.md#end-constraints-schema-169-abi-77) add start/end
tangent directions and parameter-linked strengths (schema 169, ABI 77), with
native derivative checks, exact section curves, and studio controls.
[Profile correspondence](docs/LOFTS.md#profile-correspondence-schema-171-abi-78)
adds exact per-profile start anchors and traversal reversal for constrained smooth
lofts, including hole tracks (schema 171, ABI 78). The studio also displays
resolved seam starts/traversal arrows and supports exact canvas anchor picks.
[Explicit boundary partitions](docs/LOFTS.md#explicit-boundary-partitions-schema-172-abi-79)
match different source edge counts without approximating curves or losing end
constraints (schema 172, ABI 79).

[Saved-profile lofts](docs/LOFTS.md) build solid transitions directly from sketch
faces and closed wires, including native circles, ellipses, arcs and splines.
Section edits regenerate the part; viewer spacing links to section controls.
This adds `profile_loft` in schema 77 and native wire lofts in ABI 49.

[Symmetric sketch revolutions](docs/REVOLUTIONS.md) split the total signed angle
equally about the source sketch plane, preserving native source-edge history
and linked viewer angle arcs. Schema 78 introduced the optional extent mode without a native API change.

[Hollow sketch profiles](docs/PLANAR_REGIONS.md) combine an outer profile and up to
100 separate inner profiles into one native planar face for extrusion or
revolution. Boundary checks reject crossing, touching and misplaced holes.
Schema 79 adds `planar_region`; ABI 50 also retains its extracted face history.

[Hollow path sweeps](docs/HOLLOW_SWEEPS.md) transport holed planar sections into
bent tubes and multiple-bore parts, preserving wall ancestry and linked route
controls. ABI 50 adds explicit history-preserving topology extraction; the
current model schema is 133. Rebuild the native library and Rust executables together.

[Advanced sweeps](docs/ADVANCED_SWEEPS.md) twist profiles about their paths,
scale them along it, follow guide rails and blend through further sections.
Profiles on `path_plane` datums follow constrained routes. Schema 175 adds
these options and the datum; ABI 82 adds the native operation.

[Hollow profile lofts](docs/LOFTS.md#explicit-hollow-tracks-schema-80) use explicit
inner section tracks to make tapered ducts and multiple-bore transitions.
Schema 80 adds optional `profile_loft.holes`, with native containment, crossing
checks and retained wall ancestry. Native ABI remains 50.

[Plane mirrors](docs/MIRRORS.md) create handed parts with native reflected geometry,
retained source-face ancestry and editable plane controls. Schema 81 adds
`mirror`; ABI 51 adds the native reflection operation.

[Split bodies](docs/SPLIT_BODY.md) cut a solid with an editable plane and keep
one side, the other, or both. Schema 120 adds `split`; the
[split housing](tools/model/split-housing.request.json) splits a bored block
into a cap and a base. There is no ABI change.

[Thickened sheets](docs/THICKEN.md) turn faces and open shells into solids
along, against or across their normals, with mitred sharp edges. Schema 121
adds `thicken` and ABI 62 adds `occt_bridge_thicken`; the
[thickened strap](tools/model/thickened-strap.request.json) is a pipe clamp
strap swept from an open profile.

[Sketch dimensions](docs/SKETCHES.md#axis-distances-curve-lengths-and-reference-dimensions-schema-122)
add horizontal and vertical distances, line and arc angles, curve lengths
(native for ellipses and splines), equal curve lengths, collinear lines,
coradial curves, and driven reference dimensions (schema 122); the
[dimensioned plate](tools/model/dimensioned-plate.request.json) uses them all.

[Sketch shapes](docs/SKETCHES.md#rectangles-slots-and-regular-polygons-schema-123)
expand rectangles (axis-aligned or rotated), slots and regular polygons into
ordinary constrained geometry with predictable IDs (schema 123); see the
[slotted plate](tools/model/slotted-plate.request.json).

[Elliptical arcs](docs/SKETCHES.md#authored-elliptical-arcs-schema-124--abi-63)
name start and end points on an ellipse, connect into profiles as exact
native trimmed ellipses, and take true-tangent constraints (schema 124,
ABI 63); see the [arched panel](tools/model/arched-panel.request.json).

[Conic arcs](docs/SKETCHES.md#conic-arcs-schema-125) (elliptic, parabolic or
hyperbolic, chosen by `rho`) are exact rational quadratic splines through
start, control and end points (schema 125); see the
[conic nose](tools/model/conic-nose.request.json).

[Trims between bounds](docs/SKETCHES.md#trimming-between-points-and-crossings-schema-126--abi-64)
keep a curve's span between its ends, named points or native crossings with
other curves, wrapping closed curves through their seam (schema 126, ABI 64);
see the [keyhole tag](tools/model/keyhole-tag.request.json).

[Sketch regions](docs/SKETCHES.md#several-regions-in-one-sketch-schema-127)
give one sketch several disjoint outer boundaries with their own holes; its
face output becomes a compound that extrudes into separate solids (schema
127); see the [spacer set](tools/model/spacer-set.request.json).

[Curvature continuity](docs/SKETCHES.md#curvature-g2-continuity-schema-128--abi-65)
joins sketch curves with equal native curvature as well as tangency
(schema 128, ABI 65); see the [G2 paddle](tools/model/g2-paddle.request.json).

[Sketch text](docs/SKETCHES.md#text-schema-129--abi-66) turns single lines in
installed fonts (matched strictly) into exact glyph faces for engraving or
embossing (schema 129, ABI 66); see the
[engraved nameplate](tools/model/engraved-nameplate.request.json). The
library now links FreeType and fontconfig.

[Automatic sketch regions](docs/SKETCHES.md#automatic-region-discovery-schema-130--abi-67)
split native curves at crossings and select bounded cells using named interior
points, without explicit boundary lists (schema 130, ABI 67). See the
[discovered lens](tools/model/discovered-lens.request.json) for an editable
overlap selected from two circles.

[Region composition](docs/SKETCHES.md#region-composition-schema-131) merges
selected cells sharing an edge into material regions, preserving holes and
separate bodies. Enable `region_discovery.merge_adjacent`; see the
[composed regions](tools/model/composed-regions.request.json) example.

[Sketch geometry editing](docs/SKETCHES.md#geometry-editing-schema-132--abi-68)
adds named split pieces, bounded extend-to-intersection, and seed-selected
fillet/chamfer/material-offset edits on explicit and discovered regions.
See the [edited regions](tools/model/edited-regions.request.json) example.

[Stable sketch references](docs/SKETCHES.md#stable-sketch-references-schema-133--abi-68)
connect named curves and witnessed regions to downstream topology history.
Example: [stable sketch references](tools/model/stable-sketch-references.request.json).

[Solver reliability](docs/SKETCHES.md#solver-reliability-schema-133--abi-68-unchanged)
adds safeguarded trial rejection, adaptive recovery, local finite differences,
rank certification and opt-in named-point warm starts. The viewer exposes why
solving stopped; see [reliable sketch](tools/model/reliable-sketch.request.json).

[AI sketch editing and repair](tools/model/MCP.md#sketch-edit-and-repair-workflow)
provides focused diagnosis, typed element/constraint/configuration edits,
guarded reference repair and diagnostic previews before verified publication.
Example: [sketch repair](tools/model/sketch-repair.request.json).

[Helices](docs/HELIX.md) are exact helical wires to sweep along for springs and
coils, with parameter-driven radius, pitch, turns and handedness. ABI 52 adds
`occt_bridge_create_helix_wire`; schema 82 adds the `helix` feature.

[Uniform scaling](docs/SCALING.md) resizes feature geometry about a parameter-driven
centre with a positive dimensionless factor. Schema 83 adds `scale`, linked
viewer controls and the AI example `scaled-part`. Native ABI remains 52; rebuild
the native library for the correction to factors very close to one.


The [spring AI example](tools/model/spring.request.json) combines helices with a
parameter-driven circular sweep. Coil radius, pitch and fractional turn edits
update the section orientation, native solid, linked viewer dimensions and
route overlays. See [helix viewer semantics](docs/HELIX.md#ai-example-and-linked-viewer-dimensions).

Drawings record [releases and revision tables](docs/DRAWINGS.md#releases-and-revision-tables-schema-90):
dated revisions with approvals, links to the model's revision ledger, a status
that flags model changes since the latest release, and a drawn revision table.
Schema 90 adds them; schema 156 adds revision symbols marking each release's
changes on the sheet, and a ZONE column listing their sheet zones;
schema 158 adds ordered approval workflows, with SHA-256 content digests
that show whether a drawing changed after each sign-off; schema 159 revises
multi-sheet drawings at one shared revision or sheet by sheet, with a sheet
status table.

Drawings can carry [parts lists and item balloons](docs/DRAWINGS.md#parts-lists-and-balloons-schema-87):
shown instances group into numbered items by family, parameter values, output
and material, with optional part numbers. Schema 87 adds them; schema 91 adds
nested lists that follow sub-assembly frames with hierarchical item numbers;
schema 157 merges identical sub-assemblies into one row with a quantity.

[Modeled threads](docs/THREADS.md) cut ISO 68-1 basic-profile 60° threads into rods
and holes, external or internal, either hand, with parameter-driven diameter,
pitch and length. Schema 84 adds the `thread` feature; the native ABI is
unchanged. Schema 152 lets threads and tapped holes name an ASME B1.1
Unified series and class, checked against the standard sizes, the
designation and the class's limits of size, with fit checks between
external and internal threads
([Unified classes](docs/THREADS.md#unified-inch-classes-asme-b11-schema-152)).


[Signed skin offsets](docs/OFFSETS.md) expand or contract a part using native joined
surface offsets, with linked distance/tolerance controls and retained source
history. Schema 85 adds `offset`; the native ABI remains 52. The AI example
`offset-part` demonstrates both signed distances.


[Compound tool groups](docs/COMPOUNDS.md) collect shapes without fusion or sewing.
Schema 86 adds `compound`, allowing one Boolean cut to use many cutters. The
AI example `multi-hole-plate` groups nine cylinders and cuts a parameter-driven
plate, with editable spacing, hole radius and thickness.


[Linear part patterns](docs/PART_PATTERNS.md) repeat a source shape with editable
count and step. Schema 88 adds `linear_pattern`; the native ABI remains 52.
The AI example `patterned-plate` creates its cutter grid with two chained
patterns, exposing row and column counts alongside hole radius and spacing.


[Circular part patterns](docs/PART_PATTERNS.md#circular-patterns-schema-89) create
bolt circles and signed partial radial groups with editable count and angular
step. Schema 89 adds `circular_pattern`; native ABI remains 52. The AI example
`bolt-circle` derives spacing from count and sweep, then cuts the tool group.


Pattern and compound groups now retain child ancestry. A source cutter face can
select every repeated bore after a cut, including nested patterns. Union and
intersection preserve directly grouped ancestry too. Schema 89 / ABI 52 remain
unchanged; rebuild native and Rust binaries together. See
[retained pattern ancestry](docs/PART_PATTERNS.md#retained-pattern-ancestry).


The [threaded-rod AI example](tools/model/threaded-rod.request.json) exposes
modeled threads with linked major diameter, pitch, run and derived turn labels.
Its source rod follows diameter/run edits. See
[thread dimensions](docs/THREADS.md#ai-example-and-viewer-dimensions). Current AI
examples use schema 133; native ABI is 68.


The [edge-treatment AI example](tools/model/edge-treatments.request.json)
compares rounded and chamfered blocks with linked radius/distance controls and
selected source-edge overlays. Live edits update geometry and annotations.
See [edge treatments](docs/EDGE_TREATMENTS.md); schema 91 / ABI 52 are unchanged.


The [variable-fillet AI example](tools/model/variable-fillet.request.json) adds
linked endpoint radii, interior station controls, and the complete directed
contour law. Labels show nominal law values; source-edge references are
separate from spatial station locations. See
[variable-radius viewer semantics](docs/EDGE_TREATMENTS.md#variable-radius-contour-laws).


Drawing dimension labels now use shared SVG/DXF text extents for upright,
centred placement and clearance from dimension lines, including stacked
tolerances and basic frames. See
[drawing label layout](docs/DRAWINGS.md#upright-dimension-label-layout) and the
[reproducible sheets](tools/drawing-export/README.md#dimension-layout-example).


Schema 92 adds equal-radius sketch constraints between circles and arcs. The
[AI mounting-plate example](tools/model/equal-radius-plate.request.json) solves
matched holes, assembles their sketch boundaries into a holed face, and extrudes
the solid. Geometry, constraints and linked controls follow radius edits.
See [equal circular radii](docs/SKETCHES.md#equal-circular-radii-schema-92).


Schema 93 adds [face-attached sketch definitions](docs/FACE_SKETCHES.md): a
semantic selector chooses one planar face, and its centre/oriented normal
locate the sketch. The [pocket example](tools/model/face-pocket.request.json)
follows block-height edits through its sketch, cutter and final solid. Named
persistent supports, dependency ordering and rejected-edit retention are tested.


Schema 94 adds [linked sketch projections](docs/SKETCH_PROJECTIONS.md) of named
source edges, with exact analytic lines/conics and fixed reference points.
The [projected-pocket example](tools/model/projected-pocket.request.json) uses
those references to position a constrained pocket as the block depth changes.
Native ABI remains 52.

Schema 95 adds midpoint and concentric sketch relations with solved viewer
annotations. The [concentric bushing example](tools/model/concentric-bushing.request.json)
uses a solved shared centre and bore radius to build an annular solid; the
projected pocket now positions its cut through a line midpoint. See
[sketch relations](docs/SKETCHES.md#midpoint-and-concentric-relations-schema-95).

Schema 96 adds a signed point-to-line sketch distance with perpendicular viewer
anchors. The [projected-pocket example](tools/model/projected-pocket.request.json)
drives its top-edge clearance directly from the linked solid edge. See
[point-to-line dimensions](docs/SKETCHES.md#signed-point-to-line-distance-schema-96).

Schema 97 adds independent line-to-circle and circle-to-circle sketch tangency.
The [tangent boss example](tools/model/tangent-boss.request.json) solves a circle's
position from two tangencies, then extrudes its native profile. See
[independent tangency](docs/SKETCHES.md#independent-line-and-circle-tangency-schema-97).

Schema 98 extends independent circular tangencies to directed arcs. Supporting
circle contact alone is insufficient: each arc must contain its contact.
The [arc tangent boss example](tools/model/arc-tangent-boss.request.json) builds
and extrudes an exact arc-and-chord segment. See
[arc-span checks](docs/SKETCHES.md#directed-arc-tangency-schema-98).

Schema 99 / ABI 53 add explicit clamped B-spline bases with control poles,
degree, knots, multiplicities and optional rational weights. Interpolation
remains the default when no basis is supplied. The
[rational spline cap](tools/model/rational-spline-cap.request.json) creates an
exact rational quarter-circle profile and native solid; its viewer includes
basis controls and a dashed control polygon. Rebuild the C bridge and Rust
executables together. See [explicit B-splines](docs/SKETCHES.md#explicit-b-spline-bases-schema-99--abi-53).

Schema 100 / ABI 54 add periodic explicit B-spline bases with native seam
closure. The [periodic spline pad](tools/model/periodic-spline-pad.request.json)
uses one cubic loop as its profile, with parameter-driven poles and a rational
corner weight. The viewer closes its control polygon and exposes periodic
basis metadata. See [periodic B-splines](docs/SKETCHES.md#periodic-b-spline-bases-schema-100--abi-54).

Schema 101 / ABI 55 add non-clamped explicit B-splines with named geometric
endpoints. Four solver equations place those endpoints on the native active
curve domain; endpoint tangency uses native derivatives, and mixed profiles
join actual vertices. The viewer displays measured endpoint relations and
conflicts. The [non-clamped cap](tools/model/non-clamped-spline-cap.request.json)
exercises size, rational weight and extrusion-height edits. See
[non-clamped B-splines](docs/SKETCHES.md#non-clamped-b-spline-bases-schema-101--abi-55).
Rebuild the native bridge and Rust consumers together.

Schema 102 adds `line_ellipse_tangent` with a signed left/right side and an exact
rotated-ellipse support equation. The viewer shows the actual contact and its
line projection, measured conflicts, and linked axis/angle controls. The
[ellipse tangent pad](tools/model/ellipse-tangent-pad.request.json) demonstrates
native placement, rotation and axis edits, and profile reuse on height edits.
See [line–ellipse tangency](docs/SKETCHES.md#lineellipse-tangency-schema-102).
Native ABI remains 55.

Schema 103 / ABI 56 add independent `line_spline_tangent` constraints with a
sliding contact point. Native bounded projection supplies the contact and
oriented derivative for interpolated, rational, non-clamped and periodic
splines. The viewer displays contact positions, positional residuals and
tangent sine separately. The [spline tangent cap](tools/model/spline-tangent-cap.request.json)
checks rational weight/size edits and native solid regeneration. See
[line–spline tangency](docs/SKETCHES.md#line-spline-tangency-schema-103--abi-56).
Rebuild the native bridge and Rust consumers together.

Schema 104 adds `spline_circle_tangent` for circles and directed circular arcs.
A seeded point slides along the bounded native spline while satisfying the
circular radius and tangent alignment; arc contacts must lie inside their
spans. The viewer separates positional, tangent and arc-domain residuals and
links radius, pole and rational-weight controls. The
[spline tangent boss](tools/model/spline-tangent-boss.request.json) verifies
native placement and radius/weight/height edits. See
[spline–circle tangency](docs/SKETCHES.md#spline-circle-tangency-schema-104).
Native ABI remains 56.

Schema 105 adds `spline_spline_tangent` with a seeded contact point on two
bounded native splines. Both positions and tangent alignment are measured,
including endpoints and reversed directions. The viewer exposes both native
contacts and linked controls. The
[spline tangent pair](tools/model/spline-tangent-pair.request.json) positions
an upper cap from a lower rational curve and verifies native volume and edits.
See [spline–spline tangency](docs/SKETCHES.md#spline-spline-tangency-schema-105).
Native ABI remains 56.

Schema 106 adds `spline_ellipse_tangent`, measuring independent native contacts
and derivatives on a bounded spline and full ellipse. The
[spline tangent ellipse](tools/model/spline-tangent-ellipse.request.json)
provides editable axes, rotation, spline weight and extrusion height, with
measured contact annotations. See [spline–ellipse tangency](docs/SKETCHES.md#spline-ellipse-tangency-schema-106).

Schema 107 adds `ellipse_circle_tangent` for full ellipses and circles or directed
circular arcs, with measured contacts and separate arc-domain diagnostics.
The [ellipse tangent boss](tools/model/ellipse-tangent-boss.request.json)
provides editable ellipse axes, rotation, circle radius and extrusion height.
See [ellipse–circle tangency](docs/SKETCHES.md#ellipse-circle-tangency-schema-107).
Native ABI remains 56.

Schema 108 adds `ellipse_ellipse_tangent` with measured native contacts and
derivatives on two full ellipses. The
[ellipse tangent pair](tools/model/ellipse-tangent-pair.request.json) offers
independent axis dimensions and rotation for both curves, linked contact
annotations and an extruded solid. See
[ellipse–ellipse tangency](docs/SKETCHES.md#ellipse-ellipse-tangency-schema-108).
Native ABI remains 56.

Schema 109 / ABI 57 adds native sketch profile fillets and asymmetric chamfers
at named corners of closed line/arc profiles. The
[corner treated plate](tools/model/corner-treated-plate.request.json)
shows editable sizes, the derived boundary and an extruded solid. Failed sizes
preserve accepted geometry. See [profile corner edits](docs/SKETCHES.md#profile-fillets-and-chamfers-schema-109--abi-57).
Rebuild native and Rust tools together.

Schema 110 / ABI 58 extends native fillets and chamfers to internal corners of
open line/arc profiles, preserving endpoints and bounded neighbors. The
[open corner pipe](tools/model/open-corner-pipe.request.json) edits its path and
sweeps it into a valid solid with linked corner controls. See
[open profile edits](docs/SKETCHES.md#open-profile-corner-edits-schema-110--abi-58).
Rebuild native and Rust tools together.

Schema 111 / ABI 59 accepts spline and trimmed-ellipse corner neighbors on open
and closed profiles. Fillets use the native iterative solver and keep only
bounded, tangent, minor-arc solutions. The
[spline corner pad](tools/model/spline-corner-pad.request.json) rounds and
chamfers both ends of a spline crown with linked sizes. See
[spline and ellipse corners](docs/SKETCHES.md#spline-and-ellipse-corner-neighbors-schema-111--abi-59).

Schema 112 / ABI 60 adds linked sketch patterns (mirror, linear, circular) and
sketch holes built natively without booleans. The
[mirrored flange](tools/model/mirrored-flange.request.json) mirrors a half
outline and cuts a bore and a six-hole bolt circle in one sketch. See
[sketch patterns and holes](docs/SKETCHES.md#sketch-patterns-and-holes-schema-112--abi-60).

Schema 113 models tapped holes: a hole's thread callout with `modeled` cuts an
ISO 68-1 basic internal thread from the hole entry in the same boolean cut.
The [tapped block](tools/model/tapped-block.request.json) has an M10×1.5
through tap and a countersunk M6×1 blind tap. See
[tapped holes](docs/HOLES.md#modeled-tapped-holes-schema-113).

Schema 114 adds thread `runout`: the groove fades out of the material over a
set length instead of ending abruptly, on threads and tapped holes. See
[thread runout](docs/THREADS.md#runout-schema-114).

Schema 116 adds exact rational edge import through sketch projections with
`kind: "spline"`, including periodic/non-clamped curves and trimmed conics.
The [projected spline pad](tools/model/projected-spline-pad.request.json)
uses a tilted sketch, fixed references and linked source weight edits. See
[projection limits and endpoint IDs](docs/SKETCHES.md#exact-spline-and-trimmed-conic-projections-schema-116).

Schema 117 adds `kind: "chain"` to project a connected multi-edge selection as
one rational spline boundary. Mixed line/conic/spline degrees are elevated
exactly; branching and disconnected selections fail. Try the
[projected chain pad](tools/model/projected-chain-pad.request.json) and see
[ordering, bounds and topology limits](docs/SKETCHES.md#connected-multi-edge-projection-schema-117).

Schema 118 adds named `junctions` to chain projections. Bounded source-space
matches create fixed points for constraints and dimensions, with source and
hint parameters tracked during edits. Try the
[projected junction pad](tools/model/projected-junction-pad.request.json) and see
[matching and topology limits](docs/SKETCHES.md#named-chain-junction-references-schema-118).


Schema 119 adds named finite crossings between analytic sketch projections,
with unique-match hints, constraint/dimension references, and viewer/MCP controls
from both curves. Try `tools/model/projected-intersection-pad.request.json`.
See [projected intersections](docs/SKETCHES.md#named-projected-intersections-schema-119)
for supported curve pairs and matching rules. Native ABI remains 60.


ABI 61 extends schema-119 intersection references to exact projected splines,
connected chains, and the remaining ellipse pairs. The analytic fast paths are
retained; native crossings have bounded input/output budgets and reject overlaps
or unresolved tangent regions. Rebuild the native library and Rust tools together.
Examples: `projected-spline-intersection-pad` and `projected-ellipse-intersection-pad`.
See [native intersections](docs/SKETCHES.md#native-projected-intersections-abi-61).


Schema 119 / ABI 61 now accepts stable isolated line–spline touches, including
rational, repeated-root, and endpoint cases, through exact Bézier-span distance
polynomials. Try `projected-tangent-intersection-pad`: width/height edits move a
fully constrained pad from its touch reference; a line offset rejects missing
or multiple contacts. No format/version bump is needed. See
[line–spline touches](docs/SKETCHES.md#isolated-line-spline-touches-schema-119--abi-61).
