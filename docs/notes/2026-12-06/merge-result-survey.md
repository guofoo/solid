# How Extrude decides between a new part and joining one: a read-only survey for v0.35 (received 06:47)

Asked of a read-only agent while the release check of v0.34.1 had the machine (it ran
nothing). For the one new command after the repairs (decision N-133): an Extrude that
joins the part it stands on, SolidWorks's "Merge result".

## The survey, as received (shortened only in its headings)

### 1. Where the choice is made
- `app/src/features.rs:466-485` (`make_feature_at_depth`) calls `doc.extrusion_inputs(mode, rows, rollback_body())`.
  - `Ok(Some((profile, stock)))` starts a worker build that joins the part (`start_extrusion` → `draft_extrusion`).
  - `Ok(None)` falls through to `doc.extrude(id, depth)`, a new root, and the status is `"Created {name}"`.
- The rule is in `crates/model/src/document/extrusions.rs:201-233`:
  - For a single selection `[sketch]`, it reads `sketch_stock(sketch).filter(|(_, separate)| mode == Cut || !separate)`.
  - For two selected rows (`&[a, b]`), the sketch and the selected body are always joined.
  - `if mode == Union && selection.len() != 2 && attached.is_none() { return Ok(None) }` makes the new part.
- `sketch_stock` is at `crates/model/src/document/planes.rs:186-193`. It returns a stock from, in order:
  - the face attachment (`SketchAttachment { target, grid, separate }`, `attachment.rs:10-14`);
  - the `fixed_stock` of a "(fixed)" sketch;
  - `plane_link` → `plane_stock` (`planes.rs:176-183`), the first face of the reference plane.
  - **The condition is: the sketch is on a face, on a "(fixed)" face, or on a plane made from a face, and its `separate` flag is false.** Base-plane sketches have no link. A plane offset from a base plane has no faces (`PlaneSupport::Base`, `planes.rs:23-25`), so it gives `None`.
- The rows are made by `extrude_on_body` (`attachment.rs:518-537`):
  - Inside `wrap_body(stock, ...)` it calls `doc.extrude(sketch, h)` and then `doc.combine(mode, &[stock, tool])`.
  - The Union row is `Kind::Combine { mode: Union, inputs: [stock, tool], end: Blind, negative_default: false }`, named "Union N" (`document.rs:579-595`).
  - `wrap_body` (`history.rs:364-421`) puts the Union into the stock's old input slot and re-points the sketches that follow it. It is one undo step (`adopt_staged`, `document.rs:614-619`).
  - **The target is `inputs[0]` and the tool is `inputs[1]`.** They are read back through `extrusion_settings` (`extrusions.rs:345-352`).
- Receipt: `features.rs:412` `format!("{result_name} made from {name}. Change Depth on the right")`, plus `change_notice`, for example "The bodies do not touch" (`features.rs:1105-1121`). The tool row (the Extrude) gets selected, not the Union (`features.rs:382`).

### 2. What a part is
- A part is worked out from the rows, not stored. It is a root body (a row with no parent) plus its input tree. `part_of` gives the top ancestor (`attachment.rs:156-161`).
- The heading is the first body in its stock chain (`part_names.rs:1-34`). "Part N" comes from `part_numbers` or `part_name` on that stock row; the file writes `part_number` and `part_name` (`file.rs:384-389`).
- The tree view draws one heading per root body, the stock at the same depth and tools indented (`app/src/combine/tree.rs:12-31`).
- How a Cut finds its part: `draft_cut` (`extrusions.rs:246-271`, decision N-093) tries, in order:
  1. a part selected with the sketch;
  2. `sketch_stock`;
  3. otherwise every root body (`draft_automatic_cut`, 284-299). The worker builds against each one (81-115), and parts the sketch refers to only break a tie (273-282). The refusal reads "The cut meets Part 1, Part 2. Shift-select the part..." (105).

### 3. Union as a command
- App: buttons at `actions.rs:199-201` → `commands.rs:385` → `combine_selected` (`app/src/combine.rs:156-189`).
  - Every selected row must be a root, otherwise "Choose separate bodies to combine...".
  - The first one picked is the base. The receipt is `"{name} of {n} bodies"` plus a density notice.
- Model: `combine_at` (`history.rs:337-360`) needs two or more bodies. `combine` (`document.rs:568-577`) needs distinct root bodies.
- Part 2 stops being a root, so its heading disappears. Its rows show indented under Union 1 as the tool branch.
- Delete, Union branch: `deletion.rs:147-196` (`erase_tools`). The Union is spliced out, and its tools and everything under them are removed: "Removed Union 1 with its tool Extrude 2, Sketch 2". So deleting a hand-made Union deletes Part 2 too; only an Intersect leaves its inputs as separate bodies.
- "Delete Union 1 only" (`delete_plan.rs:445-456`) is offered only when something is built on the Union.

### 4. Revolve, Sweep, Loft, Rib
- **Revolve:** the same face/plane rule. `revolve_from_sketch` checks `let Some((stock, false)) = self.sketch_stock(sketch) else { revolve_on }` (`attachment.rs:575-591`). There is no "sketch + body selected" route, because `revolve_job` takes exactly one row (`features.rs:507`). The receipt is "Created Union N" (`features.rs:534-540`).
- **Sweep and Loft:** always a new part (`sketch/sections.rs:113-134`, `137-164`, `insert_feature`).
- **Rib:** always joins a body: the selected body, else the part from `sketch_stock`, else the only body in the document; otherwise it asks "Shift-select the body..." (`rib.rs:44-62`).

### 5. The Extrude panel and the file format
- Fields: a Cut or Union made by Extrude shows `extrusion_ends::fields` → End and Depth (`refresh.rs:401-409`, `extrusion_ends.rs:20-26`). A standalone Extrude gets End via `standalone_end` (`refresh.rs:437`).
- Checkboxes are declared at `layout.rs:355-374`: `separate_body`, `both_sides`, `reverse_direction`, `whole_body`, `keep_original`, and others. Visibility is set in `refresh.rs:467-483` and the change handlers are in `actions.rs:520-595`.
- **A "Separate body" checkbox (the opposite of Merge result) already exists.** It is shown only on a root sketch that has a stock (`refresh.rs:467-469`). Its handler `doc.set_separate_body` is at `actions.rs:520-524` and `attachment.rs:330-338`; its status text is `separate_body_note` (`features.rs:548-555`).
- The flag lives on the sketch, not on the Extrude row: `"support": {...,"separate"}` (`file/sketch.rs:59`), `"fixed_stock": {"body","separate"}` (`file/sketch.rs:36`), `"plane_link": {"plane","separate"}` (`file/planes.rs:95-114`). A base-plane sketch has none of these, so it has nowhere to keep the flag.
- Versions: `VERSION = TANGENT_AT_SINCE = 45` (`file.rs:236-239`); the writer uses the lowest version a document needs (`file.rs:323-363`); readers `read_document` (`file.rs:679-688`) and `read_item` (`file.rs:913-1049`).

### 6. Demos and tests that would be affected
Only two demos press Extrude or Revolve on a plane sketch while a part already exists, and in neither does the new solid touch a part:
- `demos/v0.8.sh:608-646` (`press Revolve` at 637): the ring is y 20-30 and the plate y 0-10. It relies on two parts ("Part 2, >Revolve 1", "Exported 2 bodies").
- `demos/v0.10.sh:620-660` (`press Extrude` at 635): the boss at X 50-70 is clear of the Sweep and the Loft. It relies on "Created Extrude 1", "Part 3", "Exported 3 bodies".
- `demos/v0.23.sh:228-233` already joins a base-plane sketch by Shift-selecting the part and expects Union 1.
Every other Extrude press is in an empty document or on a face or face-made plane. Every Union or Cut press in the demos combines primitives, not an Extrude's part.

Tests, 5 in the app and 2 in the model:
- `app/src/measurement/tests.rs:298` expects "Created Revolve 1" for an Xy sketch beside a box (probably overlapping; not confirmed).
- `app/src/sketch_tools/demo_tests.rs:148-183`: the Revolve overlaps the plate and the test expects the ring's own volume.
- `app/src/sections/tests.rs:421-471`: the boss at the origin overlaps the Loft and the test expects the Extrude to be made at once, without the worker.
- `app/src/finish/tests.rs:1131-1155` checks the hint text "Extrude makes a separate body. Shift-click a body first...".
- `app/src/features/revolve_cut_tests.rs:110-140` covers the Separate body route.
- `crates/model/tests/reference_planes.rs:152, :537` call `doc.extrude` directly.

### 7. What the docs already decided
No decision on "Merge result". Related: N-057 ("Extrude and Extrude Cut on such a sketch act on that body...; Separate body makes a part of its own"), N-059 ("Extrude on a sketch on a plane that was made from a part adds to that part"), N-093 (a face sketch "belongs to its part ...: a boss from it joins the part"), N-043 ("a Cut or Union goes with its tools"). Asked for in `by-hand-v0.13.md:126`, `by-hand-9-on-v0.34.1.md:42`, `by-hand-10.md:142, 162`.

## The architect's first reading (not yet a ruling)

- **Nearly everything is there.** The join is `extrude_on_body` (an Extrude and a Union in
  one undo step), the opt-out is the sketch's "Separate body", and the choice by building
  against every part on the worker is what an automatic Cut already does
  (`draft_automatic_cut`, N-093). What is missing is one case of `extrusion_inputs`: a
  sketch with no stock of its own (a base plane, a plane offset from one) while the
  document holds parts.
- **The rule I expect to write:** such an Extrude (and Revolve) is built on the worker
  against every part, as the automatic Cut is; it joins the part it touches when there is
  exactly one; with none it is a part of its own, as today ("Created Extrude N"); with
  several it is a part of its own and the status says which parts it touches and how to
  join one. "Separate body" is shown on such a sketch when the document holds a part, and
  a flag on the sketch keeps it (a newer file version only for a document that sets it).
  No stored file builds differently: the choice is made at the command and the rows are
  stored.
- **The regression net agrees:** the two demos that extrude or revolve beside a part do
  not touch it; three app tests overlap a part on purpose and will need "Separate body"
  or a changed expectation, each read by the reviewer.
- Left for later, to be listed: Sweep and Loft always make a part; a boss made clear of
  the part and then lengthened into it stays apart.
