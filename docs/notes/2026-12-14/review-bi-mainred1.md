# Review BI of `mainred1` (Opus 5.5), 2026-12-14 12:18 to 12:30, on the trial merge `5de5838c`

Saved by the architect from the reviewer's hand-back message, unchanged.

---

Clean by N-101

I reviewed `trial/mainred1` at `5de5838c` in /Users/edwardtan/git/solid-new/.worktrees/reviewA. Both tests are right to pass, and the guard now lets through nothing real that `main`'s guard caught.

**1. The guard (`seam.rs`)**
- **Put-back:** with `field_dot` made to always return true, two tests fail. `the_window_asks_the_engine_for_pick_meaning` fails listing only `app/src/refresh.rs:93: .ends`. `the_guard_allows_locals...` fails listing all six false alarms. So over the whole tree, the only thing `main`'s guard flags and the repaired one does not is that one line.
- **Probes:** I tried 36 ways of writing a field read past the guard: `.ends`, `.faces`, `.face_names`, `.edge_names`, `.captured` and `.description` followed by parsing. They sat after `..` and `..=`, in a struct's rest (`..name.ends`, `..*name.faces`), across line breaks either side of the dot, with block, line and doc comments between the dots (some holding a dot themselves), after tuple indexes and floats, and after `[..]`.
  - The repaired guard and `main`'s guard gave the same verdict on all 36.
  - 35 are caught. One gets past both guards: `&s[..name.description.len()].starts_with("Top")`. This was already true on `main`, it searches `s` rather than the name's text, and it is not a finding against this branch.
- **Why nothing can be lost:** the comment stripper turns comments into spaces, so removing a comment never puts two dots side by side. No real field access follows a dot directly.

**2. The record (`cells.txt`)**
- **From the fixture:** `enc.solid` stores Fillet 1's picks in the order L1/L4, L1/L2, L2/L3, L3/L4, with `edges` in the same order.
- **By hand:** each edge's strip lies on a 70 mm face (Line 2 or Line 4) between two picked edges, needing 71 mm. All four strips are 70/71, beside a picked edge and on flat faces, so `named()` decides by the order of the picks: the order is (0,0), and the first pick, Line 1 / Line 4, is named.
- **Reorder probe:** at the model's level I made six reorderings of the picks with the radius at 35.5. Each named the pick that was then first: L1/L4, L1/L2, L2/L3, L3/L4, L3/L4, L1/L2.
- **Put-back:** with the two old lines restored, `table_enclosure_fillet` fails at `approx1.rs:180` with 2 cells (Open and TypedNear), both saying Line 1 / Line 4.

**Runs**

| Run | Result | Seconds |
|---|---|---:|
| Guards | 34 passed | 160 |
| `approx1` | 31 passed | 358 |
| Guard put-back | 4 passed, 2 failed | 4 |
| Record put-back | 1 failed | 85 |
| Model reorder probe | ran | 2 |

**Not run:** the app's whole crate, the model's and engine's crates, demos, volumes, and any probe written in a real source file rather than through `violations()`.

The tree is clean, and nothing of mine is running. The `pgrep` matches belong to another worker (`reviewAI`) and were not touched. Scratch files are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewBI.
