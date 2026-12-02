Your nine repairs are on `main` in v0.30.1, merged by another engineer with every one of
your tests kept. The plate that became a plug and the history request that never returned
were the two faults of that review I most wanted gone. Thank you.

A different kind of fault now, and it needs someone who reads other people's code well.

## What is wrong

Between eight and fourteen engineers work on this machine at the same time (18 logical
CPUs, a load average of 15 to 28 all day). The release gate runs every demo script and the
whole test suite in the middle of that. Twice today it could not be trusted:

- A file-lock test failed because its registry was shared by every process on the machine
  (another engineer is repairing that on `fixlock`; leave it).
- The engineer who integrates the fix branches has just reported that two Shell tests time
  out when the machine is busy, on unmodified `main` as well as on their branch: the
  pointed-cone Shell timed out in both of two runs, and the tapered Shell returned a
  preview in one. A demo (`demos/v0.16.sh`) reached its 45-second deadline waiting for a
  Shell's volume and passed on a second try. Their note is `DIR/integrator-sixth.md`.

The exact build is given 5, then 10, then 15 seconds of CPU allowance, each with a wall
clock watchdog at three times that (`crates/engine/src/display_worker.rs`,
`vendor/csg_brep_model/src/work_time.rs`; find them as they are now). When the machine is
loaded, a build that is well inside its CPU allowance can still run past the wall clock,
and the body then stays the triangle engine's preview: "about", where the test expects an
exact volume. So a test or a demo fails for a reason that has nothing to do with the code
it tests, and an engineer learns to rerun. I do not accept a pass on rerun at the gate, so
this has to be made true instead.

## What must be true

1. **A test or a demo script never fails because the machine is busy.** Find every place
   where a test or a demo depends on wall-clock time: the exact build's watchdog, waits with
   a deadline in the demo drivers, sleeps, the timing probes. For the exact build: under
   test and under the demo scripts the wall-clock watchdog is off or very long, by a
   setting that is stated in one place, and the CPU allowance still applies, so that a
   build that truly takes too long still fails. For the demo drivers' waits: a wait is for
   a condition, with a deadline long enough that only a hang reaches it, and what it was
   waiting for is printed when it does.
2. **The product's behaviour does not change**: a person at a busy machine still gets the
   preview first and "checking exact geometry again", as today. Only tests and scripts are
   given the setting.
3. **Say what the slow things are.** For the pointed-cone Shell and the tapered Shell: how
   much CPU each takes on an idle core, and where it goes. If a Shell of a cone takes
   seconds of CPU, that is a finding for its author, which you report and do not repair.
   The same for the five slowest tests of the suite and the three slowest demo scripts.
4. **Proof:** the whole suite and every demo script, three times over, while eight copies
   of the engine's test binary run in a loop beside them to load the machine: no failure.
   Say what the load average was.

## How to work

- You are on a new branch `fixload`, cut from `main` (`dbe1591`). Change tests, demo
  drivers and the one setting; touch product code only to read that setting. Name every
  file.
- Eight other engineers are at work on this machine and will slow you; that is the point.
  Do not run more than the eight loading processes of point 4, and only for that proof.
- A changelog entry at the top titled `## Fix release (number given at the merge)`: two
  lines. Three lines in `AGENTS.md` under "Checking the running app", saying what a test
  and a demo script may and may not depend on (I will edit them).
- About ninety minutes. Hand back **leading with "Can this be merged: Yes" or "No"**, in
  your last message and in `DIR/report-fixload.md`.

The environment rules are the ones you were given. Commit on `fixload` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixhist
