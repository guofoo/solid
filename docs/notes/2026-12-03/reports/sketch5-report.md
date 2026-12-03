Can this be merged: No. The recorded volume table needs approval for nine differences caused by keeping valid saved geometry.

Since `726a972c`, Open reran the solver to a tighter threshold than its final accuracy check. Only Channel’s long slot row drifted repeatedly because the solver tilted its fixed guide to satisfy the 12 mm offset, and restoring the guide left a residual for the next open, already seen on v0.32.2.

`sketch_file_roundtrip` checked 111 tracked files, with four reopens for sketches. Channel preserved all 50,065 bytes in two window saves. Tests cover face rebuilds, Row, Ring, typed profiles, centreline diameters, free geometry, Undo and Redo. A repair marks the document changed and reports its maximum movement. Legacy preview and unknown-field cleanup can normalize files.

**Measure to** offers **Centre**, **Nearest side**, and **Farthest side**. The hub frames show 2.8 mm as the bore grows from 20 to 25 mm. Tests cover fillet arcs, far and mirrored rims, centre-to-centre references, tilted and side-on refusals, and rollback. Loss reads “the rim of Hole 1 is gone. Edit the sketch to replace or release the reference.”

All targets built. Demos passed 41/41. Workspace passed 1,886 with eight ignored and solver comparison passed 579 with four ignored. Each failed only the volume test, with zero solver mismatches. The volume gate compared 38 bodies. Both cover-6x4 files, cover.solid and three pillows lose obsolete repair notices. pillow.solid and pillow-160-approx.solid gain 0.000040 mm³ and 0.0001 mm². pillow-h60-approx.solid gains 0.000061 mm³. Those three stay exact with their original face and edge counts. The table is unchanged. [Volume log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits/sketch5/gate3/volumes.log)

File version 38 is next on main. The unmerged round-Hole branch also proposes 38. No demo edits. v0.11 passed on rerun. The recovery test now awaits Recent publication. Typed-chain diameter inference deferred. Shared files were `CHANGELOG.md`, `app/src/{fields.rs,refresh.rs,file_commands/tests.rs,working_files/tests.rs}`, `crates/engine/src/lib.rs`, `crates/model/src/{document.rs,file.rs}` and `crates/model/tests/{imported_step,part_references,sketch_review}.rs`.

---

Architect's note, 2026-12-03 05:00. The engineer's "No" asks for a ruling on nine lines
of the table of volumes, and it is the architect's to give (N-085, N-094). Read from the
engineer's log: six lines "opened with a note: Sketch N was adjusted to meet its
dimensions" are gone, and three exact bodies differ in the tenth significant digit
(215555.397848 to 215555.397888 mm3 twice, 222167.666257 to 222167.666318; one area in
its last digit), with the same faces and edges. The cause is the change itself: a stored
sketch that meets what holds it to the document's tolerance (0.000001 mm) is no longer
solved again at open, so these parts are now built from the points their files hold and
not from points moved by about 1e-9 mm at every open. Accepted: decision N-094. The
branch goes back for its merge round (file version 39, since the Hole on a round face
landed first with 38), the table rewritten in a commit of its own for the architect to
read, and a word on the demo that "passed on rerun".
