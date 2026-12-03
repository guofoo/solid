# Window-to-geometry seam inventory

Production call sites on `seam` at `58f7d920`. Each entry groups adjacent uses of the same rule at one call site; a function with distinct rules may appear twice. Fixture builders and assertions are listed separately. Input intent, view-only rendering and actual document IDs on scene replies are outside these counts.

## (a) Modelling rules (18)

1. `app/src/patterns.rs:275–291` treats a displayed planar face as a possible mirror-plane pick, a classification supplied by the engine's display mesh.
2. `app/src/patterns.rs:354–393` decides which exact named picks can be used as flat planes, straight directions or round axes and derives linear spacing from edge length, all of which depend on engine reference geometry.
3. `app/src/patterns.rs:480–491` decides which pick types and nested exact results can supply a reference, which depends on the engine's reference policy.
4. `app/src/patterns/attached.rs:25–55` equates the first generated exact face with its attached extrusion or Rib, which depends on the engine's maker and document ownership.
5. `app/src/commands/picking.rs:218–222` admits only flat faces as Shell picks, which depends on engine face classification.
6. `app/src/commands/picking.rs:223–241` distinguishes a possible mirror plane from a seed click using mesh flatness, which the engine supplies.
7. `app/src/commands/picking.rs:242–245` interprets a flat face as stock instead of a circular axis, which depends on the engine's initial reference classification.
8. `app/src/parts.rs:144–157` assigns Boolean tool surfaces to the Cut or Union row and keeps modifiers as their own rows, which is document history policy.
9. `app/src/parts.rs:160–163` treats an ownerless, unmodified root as deletable as a whole, which depends on document history.
10. `app/src/parts.rs:165–187` makes Delete use a single maker or the later of two related makers on a current exact body, which depends on engine incidence and document ancestry.
11. `app/src/parts.rs:190–216` refuses a mixed or unresolved set of picked owners, which depends on document deletion rules and the window's selection intent.
12. `app/src/extrusion_ends.rs:57–64` requires a current exact named flat face for Up to Face, which belongs with engine extrusion-end references.
13. `app/src/finish.rs:255–259` treats the face's display normal as evidence for a planar finish pick, which the engine classifies.
14. `app/src/finish.rs:301–314` uses a display edge's middle for finishing, which belongs with engine edge capture.
15. `app/src/finish.rs:536–542` checks whether a repair face normal agrees with the saved pick, which depends on engine face resolution.
16. `app/src/finish/face_sketch.rs:152–186` waits for a named support on a pending body and selects a planar normal after rebuilding, which depends on engine sketch-support attribution.
17. `app/src/sections.rs:46–67,106–145` chooses Sweep profile/path candidates, Loft order and Rib stock from sketches and selection, which depends on the document's feature recipes.
18. `app/src/patterns.rs:767–827` validates pattern value ranges and nonzero spacing when editing text, which depends on the document and engine pattern constraints.

## (b) Name and mesh representation (27)

1. `app/src/parts.rs:22–40` chooses name versus point when rebinding, and uses a face's table normal on a named match; engine topology owns the resolution.
2. `app/src/parts.rs:117–132` decides a face's kind or an edge's validity from its table entry and indexes its description, which the engine supplies.
3. `app/src/parts.rs:165–175` reads incident surface makers from face or edge names to decide Delete, which belongs to engine topology and document history.
4. `app/src/parts.rs:233–251` combines maker and instance metadata with document names to describe provenance, which belongs to engine name rendering with document labels.
5. `app/src/parts.rs:260–279` takes length, area, flatness and precision from indexed tables and exactness for the single-pick caption, which are engine facts.
6. `app/src/parts.rs:282–296` repeats indexed area and length lookup for the selection total, which should use the same engine facts.
7. `app/src/parts.rs:934–949` reads names and repeat ancestry in the face table to light a history row, which belongs to the engine/document ownership mapping.
8. `app/src/patterns.rs:275–281` indexes the face table for mirror flatness, which the engine supplies.
9. `app/src/patterns.rs:358–389` resolves names and reads face and edge records for repeat references, which the engine owns.
10. `app/src/patterns.rs:403–406` equates a matching internal root tag with a reusable repeat seed, which the engine can answer.
11. `app/src/commands/picking.rs:218–245` reads indexed face normals to distinguish planar picks in Shell, Mirror and Circular Pattern, which the engine classifies.
12. `app/src/extrusion_ends.rs:61–63` uses parallel face metadata and name by index to get an exact planar reference, which the engine resolves.
13. `app/src/refresh.rs:109–110` decides a build is fully attributed by its root tag, which belongs to the engine result.
14. `app/src/replies.rs:348` keeps the old named result over a new interim result by checking for a root tag, which belongs to engine result attribution.
15. `app/src/finish/hole_position.rs:83` uses root-tag equality to decide whether the hole source needs a named rebuild, which belongs to engine result attribution.
16. `app/src/finish.rs:259` takes a flat face normal by index, which the engine owns.
17. `app/src/finish.rs:305–310` takes an edge midpoint by index, which the engine owns.
18. `app/src/finish.rs:418–423` chooses face or hit-point edge name while repairing an exact body, which belongs to engine pick capture.
19. `app/src/finish.rs:458–479` pulls captured names off a mesh as a separate command result, whose order and meaning belong to the engine's finishing command.
20. `app/src/finish.rs:541` reads a face normal by index for repair, which the engine owns.
21. `app/src/finish/face_sketch.rs:152–182` checks face name availability and reads a new face normal by index, which belongs to engine support resolution.
22. `app/src/feature_dimensions.rs:72–76` zips face names and geometry and scans the incident makers to place a feature dimension, which depends on engine topology.
23. `app/src/inspect_view.rs:76–77` gets a face record to place the section view, which depends on engine planar geometry.
24. `app/src/measurement.rs:75–100` reads the previous face normal for point-based rebinding, which depends on engine hit resolution.
25. `app/src/measurement.rs:251–294` combines indexed face and edge information with analytic measurement APIs to caption measurements, which depends on engine measurements.
26. `crates/viewport/src/view/parts.rs:27,178` maps triangles to opaque view face IDs and tests whether subpart picking is available, which the drawing membership buffers describe.
27. `crates/viewport/src/view/parts/edges.rs:286` maps an already visited drawn segment to its opaque edge ID, which the drawing membership buffer describes.

Viewport picking setup builds reverse drawing membership at `crates/viewport/src/view/picking.rs:156–160`; `app/src/replies.rs:26–34` copies those buffers to the view. They carry no feature identity or modelling eligibility.

## (c) Worker reply encoding (5)

1. `app/src/features.rs:339–364` treats a one-body extrusion result as a notification for an edit on a second channel, whereas the model's built extrusion contains both the validated edit and mesh (the historical direction-in-ID encoding is already gone).
2. `app/src/features.rs:429,465–502` treats the first job and reply ID as the selected Revolve sketch, whereas the axis and sketch belong to the command result (the current explicit-axis path already tries only one candidate).
3. `app/src/replies.rs:309–311` reads the first Revolve body ID to match the sketch against the pending request, whose identity belongs to the Revolve reply.
4. `app/src/sections.rs:146–159,186–215` puts candidate indices in body IDs and uses reply order to choose among Sweep orientations, whereas a winning candidate should carry its document feature.
5. `app/src/patterns.rs:350–423,553–576` reads a single-body reply in different stages as reference resolution or evaluation, whose payload belongs to each stage of the pattern command.

## (d) Geometry shared with the committed model (7)

1. `app/src/features.rs:99–124` walks parent frames and inverts the parent's matrix, as the document already does in `document/attachment.rs`.
2. `app/src/features.rs:125–133` picks sketch basis axes for the view, which also follow the engine plane basis.
3. `app/src/combine.rs:438–446` walks the item's ancestors for an input placement label, which belongs to the document's pose calculation.
4. `app/src/rotate.rs:11–67` composes rotations and chooses Euler representatives for interactive placement, which also lives in engine placement.
5. `app/src/sketch_tools.rs:418–436` constructs the slot preview outline, which the document constructs when appending the slot in `document/sketch/loops.rs:286`.
6. `app/src/finish/face_sketch.rs:14–34` computes an initial face sketch placement and snaps to match the document's attached sketch, whose frame is engine geometry.
7. `app/src/sections.rs:46–67` independently builds and orders the Loft sections in the UI, which are reconstructed from the saved feature in the document.

## Fixture and assertion access

The following source tests read or construct mesh or name internals to arrange real picks or verify topology. These are listed separately from window decisions. Line numbers are at the inventory revision.

- `app/src/parts.rs:363–364,399–400,466–472,496,519–521,540–541,647,678,737–740,824–825`
- `app/src/replacement.rs:357,384`, `app/src/inspect_view.rs:423`, `app/src/dimension_edit.rs:740`, `app/src/planes.rs:450`
- `app/src/commands/tests.rs:181–185`, `app/src/commands/picking/tests.rs:41,95–96,166–168,193,223,229–230`
- `app/src/tests/new_features.rs:129`, `app/src/part_sketch/tests.rs:245,252,378`, `app/src/sketch_ui/picking/tests.rs:212`
- `app/src/finish/face_sketch.rs:205–210,233–234`, `app/src/finish/tests.rs:24–28,60,120–126,208,255,277,459,483,520,1364,1394,1619,1641,1704,1832–1835,1852–1859,1932,1963,1975,1996–2006`
- `app/src/patterns/tests.rs:1273,1301–1305`, `app/src/history/tests.rs:156,510–520`, `app/src/measurement/tests.rs:32,455,519,557,592,654,717,742–744`
- `crates/viewport/src/view/parts/tests.rs:71–72,220–221,286,358–359,766`, `crates/viewport/src/view/parts/scan_tests.rs:14,37–38`, `crates/viewport/src/view/parts/section_tests.rs:108,284`
