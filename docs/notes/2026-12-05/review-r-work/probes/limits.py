from mw import OUT
p=OUT/'review-n.md';s=p.read_text()
a='crates/engine/src/hole_copies.rs:104–107 scales';b='''A second stock was one extrusion of a stepped outline. This removes the very thin Boolean pad as an explanation. With 1000000 mm built into either the sketch points or their placement, the two-hole result read about 47849.3. Translating only the finished feature to the same location retained about 47924.6 and the proper higher-stock refusal. The three respective far-origin STL attempts were explicitly rejected. See probes/placed_profile.py and work/placed-profile.log.

''';s=s.replace(a,b+a)
s=s.replace('All source mutations were confined to the archive and restored.', 'All source mutations were confined to the archive and restored.').replace('See follow-up below.', 'See N4.')
s+='''- **Nested pattern.** I mirrored the existing plate’s partial row about three planes. The mirror evaluated the nominal four locations, including the previously omitted one, and reported individual drill misses as “3 of 4 copies cut” for a single mirror transform. This is an additional way to see N1. I did not adjudicate whether a nested pattern should retry a nominal station absent in its seed. See work/ghost-terminal.log.
- **Physical keyboard.** With a tree row focused I exercised Arrow Down, Return, Space and Tab/Return during Plane and Edges. Space on a focused Hole row during Edges made the selection and subsequent Delete target agree. Return kept the unchanged edge set. I also renamed the selected row while Use Pick waited, then clicked empty space or pressed Escape. Both saves contained the new name and Delete removed nothing. See work/tree-keys.log.

## Probes not run and limits

- I did not run the full workspace suite, release gate, every demo, every sample-volume check or kernel test suite. This was a scoped pre-tag review on a shared machine. The app paths listed above were run directly on the release build. Their saved files, volume measurements, screenshots and CLI results are the evidence. I do not claim separate demo-script verdicts for them.
- I ran representative real routes and the specifically named history-loss replays. I did not re-execute all 28 earlier reviews or build historical releases. Of the previous faults I independently put four mechanisms back in the separate candidate archive. I did not mutate each of the seventeen repairs or try every combination of the six regression tables on the window.
- The 133 cells listed as unbuildable by the Delete table were not turned into working solids or counted as measured. Unchanged unit-test output and the exercised saved-document routes are distinguished in section 3.
- No system file panel was opened. STEP out and back in used the production file CLI; imported-body Properties were read in hidden, path-backed windows. I did not run a third-party CAD reader, perform dimensional metrology on manufactured parts, or visually judge the headless backend. I did not test the owner's own window or data.
- I did not infer a body from an export that was refused, or claim those refused files round-trip. Five moved copies of the three designer parts were refused as detailed in section 5. N9 identifies which far-coordinate geometry has an exported section.
- Early scratch attempts that did not complete were superseded where recorded. The initial seat/partial-hole wait assumed an exact answer even when an approximate answer or failure was terminal. The early designer-plate clicks were corrected to its visible arcs. The first UI cutter script looked for Box 2 after Box 1 had been renamed; the app had reused Box 1, and the corrected run is work/cutter-ui-replay.log. The unused probes/imported.rs helper was not built; the real CLI performed reimport. No result is credited to those attempts.
- The exploratory work did not exhaust every surface of the Boolean tool, input device, locale, density, tolerance, model scale, or possible concurrent worker completion order. The concrete placements and completion orders observed are recorded above. Application evidence is from this machine’s hidden GPU windows. I did not attempt any product fix, tag or commit.
'''
p.write_text(s)

