# capclock1, second message: the scope after your measurement (to the agy engineer), 2026-12-18

Your stop was right and the measurement is what I needed (kept at
`docs/notes/2026-12-18/capclock1-stop-handback-agy.md` in the main checkout;
decision N-444 in its `docs/DECISIONS.md`). A first allowance of nothing shows
which tests **depend** on the first allowance (148); it does not show which
are **at risk** on a loaded machine. Only a build that uses a good share of
the 5 s of CPU can pass it on a slower core. So the repair is narrower than
your list (A), and it is found by one more measurement.

**Decided:**
- **No production code changes.** Your two observations in
  `crates/engine/src/mesh_engine.rs` (a cancellation overwritten at line 535
  when `stop` answers once; a refusal that arrives after the allowance reported
  as a timeout, lines 183, 427, 535) are recorded as findings of yours and
  queued as a piece of their own. Keep that section of your report as it is.
- **The 22 refusal tests, the 3 tests that fit neither list and the 3 tests of
  list (B) are not touched.** They fail only when the allowance is nothing.

**The task now:**
1. **Measure the CPU each test's exact build uses**, for every test of your
   list (A) and for the three `DisplayWorker` wake-order tests
   (`crates/engine/tests/exact.rs`, lines 634, 647, 687). The engine has a
   `testtime` feature that times an exact attempt in CPU
   (`crates/engine/src/testtime.rs`; see `crates/engine/Cargo.toml`); use it if
   it gives the figure per build, or a probe of your own that reads the same
   work clock. CPU time, never the wall clock. A table as
   `cpu-by-test.tsv` in your report folder: test, number of exact builds, the
   largest CPU of one exact attempt in seconds.
2. **Repair every test of list (A) whose largest attempt uses more than 1 s
   of CPU**, and `extrusion_end::cap::a_through_nick_in_a_sphere_...` in any
   case (it is the one that failed). One second is a fifth of the allowance;
   an efficiency core is three to four times slower than a performance core.
   The repair is the engine's final answer: `build_within(.., LAST_ALLOWANCE)`
   inside `src/`, `build_within(.., hang())` in `tests/` (several test files
   have a `hang()` helper, for example `crates/engine/tests/fitted_edges.rs:17`;
   use the same form). No assertion is weakened and no expected figure changes.
   **List, without repairing, the tests between 0.25 s and 1 s.**
3. **The three wake-order tests:** if their builds are under 1 s, leave them
   and say so. If one is over, stop and tell me: its repair is not a
   `build_within`.
4. **Show it.** With the uncommitted zero allowance, each repaired test failed
   before (it is in your 148) and passes after. Then, with the allowance as on
   `main` and `git diff` showing only your repair, the engine's whole crate.
5. **Stop rules as before:** production code seems to need a change; a
   repaired test's expected figure would change; more than 25 tests are over
   1 s (then send me the table first).

Runs, rules and hand-back as in the brief (`report.md` rewritten whole: the
first measurement kept, the CPU table, what you changed by file, the runs, the
tests listed and not repaired, `git status --short`, `git log --oneline
main..capclock1`). Commit on `capclock1`.
