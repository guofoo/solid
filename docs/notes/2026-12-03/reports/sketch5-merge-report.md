Can this be merged: Yes

Round-edge dimensions use file version 39. Cylindrical Holes use 38. Table-only commit `dbc4733c` records exactly the nine approved changes, with the old and new entries in its message.

v0.11 entered X=15 on the boss hole. The 300-second wait for “Centre outside the face. Edit the other coordinate or press Escape to cancel.” expired with “Created Hole 1” and X=4. A late face-coordinate refresh could erase the draft before Return. Commit `eac6c04e` fixes that race and the stale checking status. The regression in `app/src/finish/tests.rs` and 12/12 window trials passed. [First failure log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits/sketch5/gate1/remaining-c/v0.11/result.log:3)

N-088 bounds the displayed measurements of saved geometry. Ideal dimensions can round differently. Iteration targets 0.00000025 mm. The saved pose allows 0.000001 mm or 0.000001° per equation, up to 0.000002 mm across a diameter.

All release targets built. Demos 44/44. Workspace 1,899 passed, eight ignored. Model comparison 591 passed, four ignored, zero disagreements. All 111 tracked files round-tripped. Volumes 38/38, all as recorded. An earlier v0.14 run missed the checking state after the box became exact. Its final run passed.
