# Model build command

`occt-model` accepts one versioned JSON request containing a saved model,
selected instance outputs, and optional parameter edits. It validates/migrates
the model, regenerates all unsuppressed instances and their requirements, then
publishes an editable model, a machine-readable report, and requested exports.

```sh
LD_LIBRARY_PATH="$PWD/build" cargo run \
  --manifest-path rust/occt-parametric/Cargo.toml --bin occt-model -- \
  tools/model/bracket.request.json /tmp/my-bracket-build
```

The destination must be new. A successful build writes `model.json` and
`report.json`; STEP defaults on, STL defaults off, and SVG previews default on.
Numbered filenames map to the ordered `outputs` entries in the report and never
use user-provided IDs as filesystem paths. STEP is one named assembly; STL and
SVG are per selected output. Select at most one output per instance, up to
10,000 outputs and 10,000 edits. Intermediate features are excluded unless
explicitly selected.

## Calling from another application

Run `occt-model --capabilities` to read a single JSON document on stdout with
schema `occb-model-capabilities-v1`. It lists the current document schema
version, CLI version, supported operations, and available schema names.
Each operation supplies `args` to place before the request and destination,
its `request_schema` name to pass to `occt-model --schema NAME`, and whether
the destination is a new file or directory. STEP and DXF import expose
`step_import` and `dxf_import` as their request schema names.

Pass `-` in the request position to send one UTF-8 JSON document on standard
input. Close the input after sending it. This works for builds, `--inspect`,
`--edit`, `--preview-edit`, `--visualize`, `--import-dxf`, and
`--import-step`. Each command takes a destination path for its results.
STEP import writes an editable model for a single solid. [Imported solids and direct editing](../../docs/DIRECT_EDITING.md#start-a-model-from-a-step-solid)

A Python caller can read the build report and exit status from the process.

```python
import json
import subprocess

result = subprocess.run(
    ["occt-model", "-", destination],
    input=json.dumps(request).encode("utf-8"),
    stdout=subprocess.DEVNULL,
    stderr=subprocess.PIPE,
)
lines = result.stderr.decode("utf-8").splitlines()
if not lines:
    raise RuntimeError(f"occt-model exited with code {result.returncode} without a report")
report = json.loads(lines[-1])
```

On success, use the report's artifact paths relative to `destination`.
On a reported failure, use `stage`, `diagnostics`, and any verification
results to decide whether to revise the request.

## Request and report contract

```json
{
  "schema": "occb-model-request-v1",
  "model": { "schema_version": 189, "...": "complete ModelDocument" },
  "outputs": [{ "instance": "bracket", "output": "body" }],
  "edits": [{
    "instance": "bracket",
    "parameter": "hole_spacing",
    "value": { "scalar": {
      "value": 35, "dimension": "length", "unit": "millimeter"
    }}
  }],
  "step": true,
  "stl": true,
  "preview": true
}
```

Add `"step_pmi": "<drawing id>"` to write that drawing's GD&T into
`parts.step` as AP242 semantic PMI on the faces its attachments name; the
report's `pmi` then says whether every item read back (`verified`), whether
anything was skipped or is not representable (`complete`), and lists each
item. The drawing's `annotation_views` are written as saved views, and the
report's `views` lists what each shows and anything that did not read back.
A drawing `dataset` is written on the root product and reported in the
report's `dataset`; `pmi.release` gives the drawing's release status.
See [Semantic PMI](../../docs/DRAWINGS.md#semantic-pmi-on-persistent-faces-schema-144-abi-70)
and [Annotation views](../../docs/DRAWINGS.md#annotation-views-schema-145-abi-71).

### Rendered views and sections

Add `"renders"` for shaded PNG images of each selected output, so a client
that reads images can check what it built: interference, bend direction,
missing or misplaced features. `{}` renders the iso, front, top and right
views at 512 px. All fields are optional:

```json
"renders": {
  "views": ["iso", "front", "top", "right"],
  "sections": [{ "id": "mid", "origin_mm": [20, 15, 12], "normal": [1, 0, 0] }],
  "size_px": 512,
  "dimensions": true
}
```

Views are in model coordinates with +Z up: `front` looks along +Y, `top`
along −Z, `right` along −X, and `iso` from the front-right-top corner; `back`,
`bottom` and `left` are the opposites. A section removes the material on the
side its normal points to, hatches the cut face and looks back along the
normal, which shows wall thickness, bores and hems in profile. A plane that
removes the whole part reports `"empty": true` instead of an image. Faces are
flat-shaded with their B-rep boundaries and silhouettes outlined, and a
corner triad shows X (red), Y (green) and Z (blue). Sheet-metal flat patterns
are ordinary outputs, so a `top` render of the flat output shows the blank,
with its bend lines dashed in blue: each bend zone's center line, each edge
tab's bend and hem folds, drawn where they lie on visible material. Their
view entries give `bend_lines`, the number of line segments (both faces).

Add `"dimensions": true` to draw dimensions on each output's standard views.
The front, back, top, bottom, left and right views get the overall width
(below the part) and height (to its right), with extension lines and arrows.
Full circles seen end-on, such as holes, bosses and shafts, get a Ø label
with a leader from their rim. Equal diameters are grouped with a count
(`Ø2 x400`), and at most 8 diameters are labelled per view. Only circles whose
rim is visible are labelled, so a hole under a washer is not. The iso view
shows the overall size as `X x Y x Z mm`. Values come from the exact bounds
and analytic circle edges, not the mesh, and are printed with at most two
decimals. Each view entry lists what it labelled under `dimensions`, as
`{kind: width|height|size|diameter, axis?, value_mm, count?}`; a diameter
with no free spot for its label has `"drawn": false`. The part is drawn
smaller to leave room. The option adds no measurable time: four 1,024 px
views of a 400-hole plate took 8.0 s with it and 8.2 s without (release
build). Scenes and sections are not dimensioned.

Add `"scene": true` to also render every selected output together (at most
64), from the same views and sections, into `scene-<view>.png` and
`scene-section-<id>.png`. Each output gets its own color, and section cut
faces are hatched in darker shades of it. Where two outputs share material,
the shared volume is drawn in translucent red through everything, so a
hidden clash still shows. The report's `scene` lists each output's color
(`parts`), every interference as `{first, second, volume_mm3, bounds_mm}`
(an exact boolean of each pair whose bounding boxes overlap; parts that only
touch do not count), and the scene's `renders`. Scene images count toward
the image limit. A 64-part scene with 63 interferences took 4.1 s.

Each output's `renders` lists `{view|section, file, width_px, height_px}` in
request order, and files are named `NNNN-<view>.png` or
`NNNN-section-<id>.png`. Limits: 8 views and 4 sections per output, 64 to
1,024 px, and 256 images per build; invalid options fail the `request` stage
before anything is built. Renders use the tessellation, not the exact
geometry, and are for visual review only; the report's measurements stay the
evidence. Edit previews and edits take the same `renders` field and render the
candidate. Measured cost: 256 images at 512 px took 3.95 s and 55 MB; 16
images at 1,024 px took 1.38 s and 100 MB.

Use the complete examples here for valid model structure: [bracket](bracket.request.json),
[enclosure](enclosure.request.json), [shaft](shaft.request.json), and
[mating shaft/sleeve](mating-parts.request.json). Their dimensions and wall
limits are demonstration assumptions, not manufacturing qualification.
[`printed-spar`](printed-spar.request.json) checks mass, heat-deflection
margin and root bending against the [material catalog](../../docs/MATERIALS.md).
[`bolted-joint`](bolted-joint.request.json) stacks plates, washers, a nut and
an ISO 4762 screw from the [standard-part catalog](../../docs/STANDARD_PARTS.md).
[`fastened-lid`](fastened-lid.request.json) fixes a lid with four counterbored
screws tapped into its base, planned by a
[fastened joint](../../docs/FASTENED_JOINTS.md); its build report lists the
screws under `fastened_joints`.

The final **stderr line** is a JSON object with schema `occb-model-report-v1`.
Exit status is zero for a completed build and nonzero for failure. Native STEP
progress can appear on stdout; use `report.json` or the final stderr line for
machine consumption. Successful reports contain selected output identities,
exact model-space bounds in millimeters, volume in cubic millimeters, BREP
validity, artifact paths, distinct generated-variant count, and all generated
part/assembly verification results, and, for outputs built from
[fastened joints](../../docs/FASTENED_JOINTS.md#reports), each joint's screw
and parts list under `fastened_joints`. Results preserve exact versus sampled
evidence, measurements with limits/units, and witnesses where available.
`built` means regeneration and requested publication completed; inspect
individual results for unmet preferred/advisory requirements. A model without
requirements has no verified engineering intent.

Failures report `stage`, `message`, and structured kernel diagnostics when
available, including feature/operand/selector IDs and native code/name.
When required requirements fail, nothing is published and the failure (stage
`regeneration`) carries the same verification table an accepted build reports,
so a client can repair from the evidence:

- `accepted: false` and `required_failures`, the `scope/requirement` labels
  that rejected the build (the message names the first ten);
- `verification`: every result with its status, measured value and limits,
  exact or sampled evidence and witness points, failures first;
- `verification_counts`: `total`, `passed`, `failed`, `required_failed` and
  `omitted`;
- `outputs`: validity, volume and exact bounds of each selected output, as
  measured on the rejected geometry, and `outputs_omitted`;
- `generated_variants`.

Rows and outputs are capped at 500 each, so the report stays one bounded JSON
line; 600 failing instances produced a report under 700 KB. Only required
failures reject a build; preferred and advisory failures stay in an accepted
build's table. Failed geometry or failed requirement evaluation still fail
with their own message and kernel diagnostics.

## DXF export

Add `"dxf": {}` to a build request to write `NNNN.dxf` for each selected
output. It is a cutting profile of the output's largest planar face, or of the
face `"face"` selects. It has an `OUTLINE` layer, a `HOLES` layer and, for a
sheet-metal flat pattern, a `BEND` layer, with exact lines, arcs, circles,
ellipses and splines in millimeters. `"bend_lines": false` omits the bends.
Each output reports `dxf`: the file, entity and layer counts, the face area,
the bounds and the plane frame. See [DXF export](../../docs/DXF_EXPORT.md).

## DXF import

`occt-model --import-dxf REQUEST.json NEW_RESULT.json` turns a DXF file's 2D
outlines into a `sketch_face` feature. The request is
`{"schema": "occb-dxf-import-v1", "dxf": "<file text>", "feature_id": "outline", "options": {"layers": [...], "unit": "inch", "tolerance_mm": 0.001}}`.
The result (`occb-dxf-import-report-v1`) holds the feature, the import report
(units, imported and skipped entities, loops, holes, regions, open curves,
bounds) and `face`: whether the face builds, with its area. Nothing else is
built or published. The example drawing is
[`dxf/bracket.dxf`](dxf/bracket.dxf); see [DXF import](../../docs/DXF_IMPORT.md).

## Edit and repair loop

1. Build `bracket.request.json` into a new directory.
2. Add the `hole_spacing` edit above and build into another directory.
3. Change `thickness` to 1 mm: the required 2 mm minimum-wall check rejects it.
4. Change `thickness` to 5 mm and build again.
5. For subsequent edits, place the last accepted `model.json` into the next
   request's `model` field. Stable requirement IDs and review history persist.

The command never edits the input or overwrites a previous output directory.
No files are published for validation/regeneration/selection failures. Export
failures attempt to remove only the newly created directory. Treat the report
as the completion marker; abrupt process termination can leave partial files.
The saved model preserves drawing/mesh definitions and authoring metadata;
transient generation-state records are cleared so old accepted-state snapshots
are not misrepresented as the new build's managed revision.

SVGs are isometric hidden-line previews using 32 samples per edge, bounded to
one million vertices per selected output. They support visual review; exact
CAD and requirement measurements come from the BREP. This is a one-shot CLI. The [MCP adapter](MCP.md) exposes generated schemas,
examples, builds and artifact resources to AI clients. Interactive shared
sessions, concurrency revision checks, automatic design planning and
stress-analysis certification remain outside this tool.
Existing drawing definitions can be exported with `occt-drawing-export` or
MCP `occt_export_drawings`. MCP also exposes measurement inspection, motion,
balance, linkage branch search and semantic document merge; see the
[command workflow](MCP.md#drawing-inspection-and-mechanism-workflow).

### Supplier revision reference checks

Include `reference_checks` in a guarded edit request to check the interfaces
that must survive a revised STEP source. Choose the instance and feature output
for a named face or edge selector. For a datum, choose the instance and datum ID.
For example, these checks target the `source` output of an imported housing.

```json
{
  "reference_checks": [
    {"kind": "named", "instance": "housing", "output": "source", "name": "mounting-face"},
    {"kind": "named", "instance": "housing", "output": "source", "name": "bore-rims", "expected_count": 2},
    {"kind": "datum", "instance": "housing", "name": "mounting-plane"}
  ]
}
```

With `--preview-edit`, the report lists `reference_checks` in request order.
A row can be `resolved`, `missing`, `ambiguous`, or `unavailable`. Named
checks default to one match and may specify the expected count for a group of
faces or edges. Resolved datums include their family-local geometry. An
unavailable row explains why the requested geometry could not be checked.
Check the imported `source` output to diagnose references when downstream
features fail. A preview with failed reference checks still writes its
diagnostic report and skips optional PNG rendering.

`--edit` requires every supplied check to resolve before publishing a build.
When any check fails, its error report carries the same rows at stage
`references`. Use a guarded `replace_reference` or `replace_datum` change
to repair the failed interface, then retry against the last accepted model.
A passing reference table verifies the specified interfaces. Publishing still
requires successful regeneration and engineering checks. Each request accepts
up to 256 reference checks and checks the selected configuration, or the base
assembly when `configuration` is omitted.
The same field is available in the MCP tools `occt_preview_edit_build`
and `occt_edit_build`.

### Edit assembly configurations

Use `add_configuration`, `replace_configuration`, or `remove_configuration`
in a guarded edit's `changes` array. Configuration edits address the assembly
directly. An addition requires a new ID. A replacement or removal requires the
complete `expected` configuration from the accepted `model.json`. A replacement
keeps that ID and supplies the new `configuration` definition. Definitions can
set `overrides` by instance and parameter, and list `suppressed` instance IDs.
Configuration edits are recorded in the revision history.

Model schema 189 lets a configuration supply its own `placements` and
`relationships`. `placements` maps instance IDs to local placements.
`relationships` maps a mate ID to a replacement or configuration-only mate,
or to `null` to disable an inherited mate. A `relationship_satisfied`
requirement checks the mate where it is active and reports it as inactive
elsewhere.

For example, replace the `compact` configuration's suppression list.

```json
{
  "action": "replace_configuration",
  "expected": {"id": "compact", "suppressed": ["high", "spacer"]},
  "configuration": {"id": "compact", "suppressed": ["high"]}
}
```

### Verify multiple assembly configurations

Add `configuration_checks` to verify named configurations of the candidate
before accepting it. The checks can include configurations added or replaced in
the same edit. If you omit both `configuration` and `configuration_checks`, the
edit verifies geometry using the base assembly.

```json
{
  "configuration": "compact",
  "configuration_checks": {
    "configurations": ["compact", "tall"],
    "bom_drawing": "assembly-bom"
  }
}
```

Each named configuration must regenerate, pass its required engineering
checks, and resolve the supplied `reference_checks`. Use shared references
that should be available in all the selected configurations. Supply
`bom_drawing` to include a drawing's parts list with quantities and its
configuration-specific membership.

Preview and edit reports include `configuration_checks_passed` and a
`configuration_checks` row for each requested configuration in order. Each
row includes its verification evidence and any required failures. A geometry
or parts-list error is reported on the affected row. Verification, required
failures, and BOM tables show up to 32 rows each, with full counts.
An edit blocked by these checks reports stage `configurations` when the
active reference checks have passed. The `configuration` field on build and
edit requests selects the configuration for outputs and rendered views.
The saved model keeps the base assembly and all named configurations. The
request can specify up to 16 distinct configurations and 256 reference
evaluations across them.
The CLI and the MCP edit tools use the same request field.

### Edit placements and mates

Use `replace_placement` to set an instance's local placement, guarded by its
current `expected` placement from the accepted model. Use `add_relationship`,
`replace_relationship`, or `remove_relationship` to edit a mate between two
named instance datums. Replacement and removal require the whole `expected`
relationship. A replacement retains its ID.

```json
{
  "changes": [{
    "action": "add_relationship",
    "relationship": {
      "id": "cover-seat",
      "kind": "coincident",
      "first": {"instance": "housing", "datum": "seat"},
      "second": {"instance": "cover", "datum": "underside"}
    }
  }],
  "placement_solve": {
    "free": [{
      "instance": "cover",
      "expected": {
        "translation": {
          "x": {"value": 0, "dimension": "length", "unit": "millimeter"},
          "y": {"value": 0, "dimension": "length", "unit": "millimeter"},
          "z": {"value": 25, "dimension": "length", "unit": "millimeter"}
        },
        "rotation": null
      }
    }]
  }
}
```

The solver uses the request's `configuration`, or the base assembly when
omitted. It moves only the listed instances and reports the solved placements,
relationship residuals, and remaining degrees of freedom. The `expected`
placements match the accepted model, including when the same edit sets a new
starting placement. Mate endpoints can use declared points, axes, and planes,
as well as planes and circular-edge axes derived from generated geometry. For a supplier STEP solid, define
the housing datum as a `face_plane` with the STEP feature as `input` and a
selector such as `{"named": "mounting-face"}` as `face`.

To save a solved pose for one assembly variant, select it with `configuration`
and set `placement_solve.scope` to `configuration`. The placement guards match
the accepted variant's effective placements. The default `shared` scope saves
solved placements in the base assembly. Use `configuration_checks` to check
each selected variant with its own placements and mates.

Preview and edit report checks for new and replaced mates and for mates that
touch moved instances. Geometry-backed mates are also checked when an edit
changes their source geometry. When a revised STEP face moves, list the
components the solver may move in `placement_solve.free`. A lost or split
face appears as `missing` or `ambiguous` in the mate report and blocks
publication until the selector is repaired. A mate with a suppressed component
is marked `suppressed` in that configuration. Use `configuration_checks` to verify the
same solved placements and the model's engineering requirements in other
variants. An unsolved placement, an affected mate that fails its check, or a
required engineering failure blocks publication.

#### Solve several configurations in one edit

Use `configuration_placement_solves` when a revision needs to move parts in
several variants. Each entry has a `configuration` ID and a `free` list with
the same `instance` and `expected` placement fields as `placement_solve`.
The expected placements come from the accepted model for each named variant.
Choose one of these two solve fields per request.

The solver works on each configuration independently and reports the results
in request order under `configuration_placement_solves`. Every solved
configuration is automatically included in `configuration_checks`. Extra
configurations and a BOM drawing can still be supplied there. The edit is
published only when all requested solves, reference checks, and required
engineering checks pass. `configuration` still selects which variant to
export. A request can solve up to 16 configurations, with up to 128 free
instances per configuration and 256 across the request.

#### Guided repair for STEP mates

`--preview-edit` and `occt_preview_edit_build` report `repair_options` on
`relationship_checks` rows for missing or ambiguous face planes and circular
edge axes sourced from a STEP feature. Look in the selected configuration's
results when the failure occurs in a secondary configuration. The preview keeps the failure
status while showing the available repairs.

- `selector_matches` lists eligible topology returned by the existing
  selector. `step_output` lists alternatives when that selector cannot return
  candidates. Candidates are ordered by alignment and proximity when the
  accepted datum resolves.
- Each candidate includes its family-local `center_mm`. Planar faces include
  `normal` and `area_mm2`. Circular rims include `axis_direction` and
  `radius_mm`. A `change` is provided for a candidate uniquely identified by
  a centroid selector within 0.01 mm. Circular rim repairs also guard the
  radius. Planar repairs retain the original face offset.
- Copy the chosen candidate's `change` into the same revision request,
  replacing any existing change for that datum. Keep `placement_solve` and
  `configuration_checks` in the request. Preview again to see the solved
  placement and clearance checks before submitting the guarded edit.

Preview shows up to eight candidates per repair target, with the full count.
It examines up to four repair targets per configuration and scans STEP
outputs with up to 2,048 faces or edges per target.

#### Replace a supplier component

Use `replace_component` for an independent base instance. Set `instance` to
its ID and `expected` to the complete instance node from the accepted model.
Set `family` to the replacement family ID. To register a new supplier part in
the same edit, include `add_family` with its complete `definition`.

Supply a `datum_map` from the existing component's named datums to the
replacement datums, including identity mappings for names you keep. This
rewires assembly mates, configuration-specific mates, and datum clearance
requirements. The replacement retains the instance ID, placement, frame, and
configuration membership. Existing instance overrides carry forward unless
you supply an `overrides` map. Keep output IDs that the assembly checks or
drawings use available on the replacement family.

All named configurations join the verification pass. Use
`configuration_placement_solves` when each variant needs to reposition its
mated components. Include `configuration_checks.bom_drawing` to get each
variant's candidate BOM and `bom_changes` showing the previous and new part
numbers and quantities for swapped components. An unmapped assembly datum
or a failed required fit check blocks publication.

#### Concentric mates on STEP bores

Model schema 188 adds `circular_edge_axis`. Select an analytic circular rim
on the imported solid. Mate the resulting axis to a fastener's shank datum
using `coincident`, then use `minimum_clearance` to check physical fit across
configurations. The datum uses the rim's measured center and axis direction.

```json
{
  "id": "mounting-bore",
  "kind": {
    "circular_edge_axis": {
      "input": "supplier-step",
      "edge": {"named": "mounting-bore-rim"}
    }
  }
}
```

## Checks and scale

The command tests cover bracket creation, spacing edits, failed-wall rejection,
repair, STEP re-import, STL/SVG generation, source/accepted-output preservation,
schema migration, and malformed requests/edits/selections. The example and
focused scale checker builds the four original examples and verifies a 1,000-instance report
with one shared variant within a 10-second budget:

```sh
OCCT_BRIDGE_LIB_DIR="$PWD/build/bench" LD_LIBRARY_PATH="$PWD/build/bench" \
  cargo build --release --manifest-path rust/occt-parametric/Cargo.toml --bin occt-model
LD_LIBRARY_PATH="$PWD/build/bench" \
  python3 tools/model/check.py rust/occt-parametric/target/release/occt-model
```

[The MCP adapter](MCP.md) now exposes this contract as AI tools with generated
feature/parameter schemas and example/artifact retrieval.

Read-only [model inspection](MCP.md#inspect-existing-parts-before-editing) now
returns paged parameters, feature inputs, requirements and reference geometry,
plus optional native face/edge measurements and semantic selector queries.
Use `occt-model --inspect REQUEST.json NEW_REPORT.json` directly or the MCP
`occt_inspect_model`/`occt_inspect_build` tools. Geometry queries use family-local
feature-authoring coordinates; assembly placement is reported separately.
Use `instance` plus `loft_feature` for isolated exact profile/correspondence
diagnosis, including a failing loft. This reports paged source/aligned edge
counts and alignment issues without constructing or certifying the solid.
For hollow lofts, paged station records also validate native planar material
regions and report remaining area, coplanarity and hole-clearance errors.

[Guarded model edits](MCP.md#guarded-edits-and-revision-history) add/replace/remove
features by family and stable ID, add new parameters/requirements/references,
and record verified changes in the saved revision ledger. Use
`occt-model --edit REQUEST.json NEW_BUILD_DIRECTORY` or `occt_edit_build` with
the fingerprint of an accepted snapshot. Existing requirements and source
builds are preserved; stale guards and rejected/no-op edits publish no new build.

[Annotated sketch and 3D previews](VIEWER.md) now add `viewer.html`, `view.json`
and annotated SVG snapshots whenever previews are enabled. Labels link to
parameters/requirements, sketch symbols show actual solver results, and failed
checks are visible. Use `--visualize` / `occt_visualize_model` for diagnostic
proposals that cannot pass normal build verification.

Sketch authoring now supports [guarded editing and repair](MCP.md#sketch-edit-and-repair-workflow):
inspect `sketch_feature`, propose typed `edit_sketch` operations, preview with
`occt_preview_edit_build`, and publish through `occt_edit_build` after review.
Use `--preview-edit REQUEST.json NEW_DIRECTORY` for the same diagnostic preview
without MCP. The `sketch-repair` example contains a duplicated driving angle.

`constrained-loft.request.json` demonstrates exact profile-loft start/end tangent
directions and parameter-linked strengths (schema 169); see [constrained lofts](../../docs/LOFTS.md).

`normal-profile-loft.request.json` uses profile-derived end normals and
parameter-linked strengths (schema 170, ABI 77 unchanged).

`aligned-profile-loft.request.json` uses schema 171 / ABI 78 to align both circular
seams with parameter-driven `profile_loft.correspondence` anchors. The map is keyed
by source profile ID and supports optional `start_point` length vectors and
`reverse` flags. Manual correspondence requires a smooth end-constrained loft;
unknown IDs or anchors off regenerated boundaries are errors. See
[the supported anchor geometry](../../docs/LOFTS.md#profile-correspondence-schema-171-abi-78).

`partitioned-profile-loft.request.json` (schema 172 / ABI 79) uses three exact
`split_points` on a copied circle boundary to match a four-edge diamond. Both
profile-normal end constraints remain enforced, and original source-edge
ancestry reaches every generated wall. Split vectors support parameters and
participate in incremental invalidation. All executable examples use schema 172.
MCP exposes `partitioned-profile-loft`, `constrained-loft`, `normal-profile-loft`
and `aligned-profile-loft` through `occt_get_example` and example resources.

## Current AI authoring catalog

MCP discovers every local `*.request.json` automatically and exposes the
generated `occt://catalog` resource with the running binary’s model schema,
feature operations and capability counts. See [MCP discovery](MCP.md). Wire
tests validate all examples against their generated build, view or command schemas.

Manufacturing build requests include [hemmed tray](hemmed-tray.request.json)
(folded and flat outputs, closed hem, side walls and a bend-crossing slot) and
[tapped shell](tapped-shell.request.json) (open-top shell and a cosmetic M6
thread declaration on its bottom-wall bore). Both export STEP and interactive
viewers. Dimensions, bend allowances and thread engagement are example
assumptions; see [the workflow](MCP.md#manufacturing-examples).

## External AI design systems

The model commands and MCP tools can serve a separate AI design harness that
maintains domain references, construction recipes and a component knowledge
graph. That caller chooses the design and detail; this project executes typed
geometry and returns verification evidence, views and editable models. See
[the responsibility boundary and furniture example](../../docs/AI_DESIGN_SYSTEMS.md).
This usage pattern adds no agent runtime or knowledge-graph format to the engine.

[Feature timeline controls](../../docs/FEATURE_HISTORY.md) add checkout,
suppress/restore and move actions to guarded edits and report each feature state.
