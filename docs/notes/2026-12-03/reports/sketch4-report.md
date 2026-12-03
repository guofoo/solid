Can this be merged: No

`sketch4` and `names2` both write file version 36. Landing order is unresolved. `sketch4` is clean at `33ca319f` with `main` merged through `ce8038a3`.

1. The redrawn clevis reported one degree of freedom and named Arc 1. The repeated Tangent and left Length were refused. Base depth 12 to 16 kept the ear at 953.429 mm². The duplicate Tangent committed a drifted support pose whose near-extremum Jacobian inflated the rank. The Length guard missed that the fixed radius and coordinates already set the length at the extremum.
2. A mirrored point drilled two holes on the window. Model tests covered mixed seeds, movement and refusal of an on-axis point.
3. Pick a point or parallel side, then the centreline. Place the label across it for Diameter or on the near side for Radius. **Measure as** switches either way. The hub went from Ø20 to Ø25 and held the Ø90 flange. Automatic conversion of typed segments was cut. Older sketch round-trips passed.
4. Revolve built from the open sketch. The queued Extrude test committed the pending dimension first. Sweep finished its path and asked for the profile. Unfinished outlines stay open when a feature needs them closed.
5. Picking tests cover a 2 mm side and its corners at three zooms. Origin keeps its name. Dimension takes another pick or empty space for length.

Demos v0.5, v0.8 and v0.10 check named freedom. v0.22 preserves the support conflict with an independent Fix. v0.30 places lengths with empty clicks.

Shared files include `app/src/{actions.rs,commands/picking.rs,commands/tests.rs,fields.rs,layout.rs,refresh.rs}`, `crates/engine/src/{lib.rs,part_reference.rs}` and `crates/model/{src/file.rs,tests/imported_step.rs}`.

All release targets built. 41/41 demo runs passed. Release tests passed 1,853 with 8 ignored. Solver comparison passed 560 with 4 ignored. All 38 volumes matched. Hidden windows quit.

---

Architect's note (2026-12-03, 02:50). The engineer's "No" had one reason: `sketch4` and
`names2` both took file version 36, and the order of landing was not settled. It is
settled by landing (decision N-056): `sketch4` was ready first and keeps 36; `names2`
takes 37 in its merge round. Merged as v0.33.4 without conflict; every target compiled,
tests included. The demo scripts it changed, read by the architect: `v0.5.sh`, `v0.8.sh`
and `v0.10.sh` expect the status with the free thing named; `v0.30.sh` clicks empty space
after a line for its length (the architect's ruling: a step longer, as in SolidWorks);
`v0.22.sh` sets up its support conflict with one locating dimension and a Fix, because a
Fix on a point that two dimensions already locate is now refused as adding nothing. Each
checks what it checked before.
