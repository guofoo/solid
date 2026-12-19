# copysay1 round 8 · N-520 / N-531 · 2026-12-19

**Stopped before the cut.** The sandbox refused the required merge of `main` at `36624eb3`. The branch remains clean at `399e1b38`. I did not retry the refused step or attempt another merge route.

```text
git merge --no-edit main
fatal: update_ref failed for ref 'ORIG_HEAD': cannot lock ref 'ORIG_HEAD': Unable to create '/Users/edwardtan/git/solid-new/.git/worktrees/trialA/ORIG_HEAD.lock': Operation not permitted
```

**N-520 also needs a clarification.** Removing `removed_owners`, `remember_removed_names` and every “(removed)” conflicts with matching main byte for byte. Main already has all three. Its `crates/model/src/document.rs:793–804` records owner names and line 751 adds “(removed)” for a missing owner. Its `crates/model/tests/removed_owner.rs` requires “Counterbore (removed)” after reopening.

I recommend preserving main’s owner handling and removing only the branch’s additions for removed repeats. Main reads and writes `removed_owners` in `crates/model/src/file/names.rs:46–48,190–194`. For a valid pick carrying both keys, its unknown-field warning is “1 unrecognised field (removed_repeats). Save will not keep it”. Save retains the owner pairs and drops the repeat key.

## Evidence before the merge

[Preflight table](r8/preflight.tsv) compares BP’s existing paired files from cause, repeat-low, rename, edge and the seven removealone1 controls. BP’s main was `ff2fa610`. Its `app/` and `crates/` have no diff against `36624eb3`.

| Existing evidence | Count |
|---|---:|
| Paired files inspected | 32 |
| Identical bytes between BP’s main and trial | 15 |
| Main files with removed_owners | 17 |
| Main files with removed_repeats | 0 |
| Trial files with both keys | 17 |
| Main controls with removed_owners after removal | 7/7 |

For example, `cause-main/failed.solid` contains `"removed_owners":[[3,"Mirror 1"]]`. Deleting that key alone would change the file’s bytes.

## Scope and end state

The merge refusal prevented the three-build measurement. No cut cells were evaluated, so the equality, Hole-notice, other-difference and window-only counts are undetermined. The go-on rule remains undecided. I made no source or changelog edits, removed no tests and made no commits.

I did not run the take-out, engine or model suites, guards, app modules or volumes. I did not start windows, list processes or run demos under N-531. No test timings are available. The evidence check finished at 09:47:55 PST from `date`.

[`git log --oneline 399e1b38..HEAD`](r8/commits.txt) and [`git status --short`](r8/status.txt) both returned empty output.
