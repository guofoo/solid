from pathlib import Path
root=Path('vendor/csg_brep/src')
p=root/'kernel.rs'
s=p.read_text()
i=s.index('/// Opt-in fixes of upstream SMLib')
j=s.index('#[derive',i)
s=s[:i]+'''/// Opt-in fixes, all off by default (upstream behaviour). Set them on
/// [`Kernel::fixes`] before running operations. For upstream issues the fields
/// cite the fork's records (`WR-…`) and tracker numbers where available
/// (see ATTRIBUTION.md, "References in comments"). Local fixes cite Solid decisions.
'''+s[j:]
i=s.index('    /// Close gaps in the trim loops')
j=s.index('    pub offset_close_inset_loop_gaps',i)
s=s[:i]+'''    /// Solid's own switch (N-717, no record in the fork's tracker). The fork
    /// closes gaps on every extended offset since 7ff0a94. This switch covers
    /// only inward solid offsets with extended convex edges. Where four faces
    /// meet, the moved planes can need two vertices and a short edge. Closing
    /// the loops before merging preserves that edge. Failure can refuse a Shell.
    ///
    /// Solid offset dispatch already implies extended edges here. The facade
    /// never asks for an outward extended solid offset, and local operations
    /// already close gaps under `local_operation_step_walls`. The kernel tests
    /// in `inset_mitre` exercise the direction and operation checks directly.
'''+s[j:]
p.write_text(s)
root=root/'offset/offset_executive'
p=root/'step_gaps.rs'
s=p.read_text()
s='''//! Closing gaps in extended offset loops (fork 5d428ae, 7ff0a94, 34318f4).
//! Solid opts in for local operations under `local_operation_step_walls` and for
//! inward mitred solid offsets under `offset_close_inset_loop_gaps` (N-717).
'''+s[s.index('//!\n//! Upstream'):]
i=s.index('    /// `CloseLoopGaps`')
j=s.index('    /// Each face is searched',i)
s=s[:i]+'''    /// `CloseLoopGaps` (fork 7ff0a94). The fork closes every extended offset.
    /// Here a local step can leave an edge behind, or mating inward mitred
    /// edges at a four-face corner can leave two distinct intersections.
    /// Where consecutive uses no longer meet at their shared vertex, extend
    /// the short edge to it by a straight segment on the extended surface and
    /// split there, or trim the edge if the vertex moved into it.
'''+s[j:]
p.write_text(s)
p=root/'p2.rs'
s=p.read_text()
i=s.index('            // Not upstream (opt-in, fork source fork 5d428ae')
j=s.index('            let step_walls',i)
s=s[:i]+'''            // The fork closes every extended offset (5d428ae, 7ff0a94).
            // Here local steps and inward mitres share that pass. Only local
            // steps also split edges running past a step wall's corner.
'''+s[j:]
p.write_text(s)
