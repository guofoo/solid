import sys, os

R = '/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/'
M = 'crates/engine/src/mesh_engine.rs'

T = {
    'worker_ends': (
        M,
        [
            ("|| matches!(reason, Approximation::MeshOnly | Approximation::WorkerStart | Approximation::WorkerStopped(_))",
             "|| matches!(reason, Approximation::MeshOnly)"),
        ],
    ),
    'link2_stock': (
        M,
        [
            ("            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&cut.result));",
             "            let _ = moved;"),
        ],
    ),
    'link3_stock': (
        M,
        [
            ("            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&before.mesh));",
             "            let _ = moved;"),
        ],
    ),
    'link2_blend': (
        M,
        [
            ("            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&cut.result));\n            count_moves(graph, engine, &mut picks.spread, &cut.moves, stop)?;",
             "            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&cut.result));"),
        ],
    ),
    'plain_blend': (
        M,
        [
            ("            let cut = blend_checked(graph, engine, stop, source, edges, *size, round)?;\n            count_moves(graph, engine, &mut picks.spread, &cut.moves, stop)?;",
             "            let cut = blend_checked(graph, engine, stop, source, edges, *size, round)?;"),
        ],
    ),
    'revolve': (
        M,
        [
            ("            count_moves(graph, engine, &mut picks.spread, &[(source, placement_matrix(at, rotate), rotate != [0.; 3])], stop)?;",
             "            let _ = (&at, &rotate);"),
        ],
    ),
    'holes': (
        M,
        [
            ("            count_moves(graph, engine, &mut picks.spread, &tool_moves, stop)?;",
             "            let _ = &tool_moves;"),
        ],
    ),
}

if __name__ == '__main__':
    mode = sys.argv[1]
    if mode == 'verify':
        for name, (rel, reps) in T.items():
            s = open(R + rel).read()
            for a, _ in reps:
                c = s.count(a)
                assert c == 1, f"{name} in {rel}: count={c} for {a!r}"
        print("ALL 7 R2 TAKEOUT TARGETS UNIQUE AND VALID")
        sys.exit(0)
    name = sys.argv[2]
    rel, reps = T[name]
    path = R + rel
    bak = f'/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/r2_bak_{name}'
    if mode == 'apply':
        s = open(path).read()
        open(bak, 'w').write(s)
        for a, b in reps:
            assert s.count(a) == 1, f"{name}: count={s.count(a)} for {a!r}"
            s = s.replace(a, b)
        open(path, 'w').write(s)
        print(f"APPLIED {name} to {rel}")
    elif mode == 'restore':
        s = open(bak).read()
        open(path, 'w').write(s)
        os.utime(path, None)
        os.remove(bak)
        print(f"RESTORED {name} to {rel}")
