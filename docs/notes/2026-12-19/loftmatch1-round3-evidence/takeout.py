import sys
C = sys.argv[1]; which = sys.argv[2]
def edit(path, pairs):
    p = f'{C}/{path}'; s = open(p).read()
    for a, b in pairs:
        assert s.count(a) == 1, (which, a[:70], s.count(a))
        s = s.replace(a, b)
    open(p, 'w').write(s)
S = 'crates/engine/src/sections.rs'
if which == 'item1':
    edit('crates/engine/src/mesh_engine.rs', [("let edges = crate::finish::carried_picks(graph, source, &mesh, body, edges, stop);", "let edges = edges.to_vec();")])
elif which == 'item2':
    edit(S, [("let tag = if flat { planar } else { 0 };", "let tag = if false && flat { planar } else { 0 };"),
             ("let tag = if flat_ends { planar } else { 0 };", "let tag = if false && flat_ends { planar } else { 0 };")])
elif which == 'item3':
    edit(S, [("if slight[pair_of[r]][i] && step_of[r] % 2 == 0 {", "if false && slight[pair_of[r]][i] && step_of[r] % 2 == 0 {"),
             ("if corner[pair_of[r]] && !flat && !slight[pair_of[r]][i] {", "if false && corner[pair_of[r]] && !flat && !slight[pair_of[r]][i] {")])
elif which == 'item4':
    edit(S, [("let (ia, ib) = (ring_corners(a, oa), ring_corners(b, ob));", "let (ia, ib) = (corners(a), corners(b));\n    let _ = (oa, ob, ring_corners);")])
elif which == 'item5':
    # Stage 2's twist: across the plane through a[i], a[i+1] and b[i], with the pair's height.
    edit(S, [
        ("fn joined_rings(loops: &[Vec<P2>], straight: &[bool], stop: &dyn Fn() -> bool) -> Result<Joined, BuildError> {",
         "fn joined_rings(loops: &[Vec<P2>], straight: &[bool], heights: &[f64], stop: &dyn Fn() -> bool) -> Result<Joined, BuildError> {"),
        ("        let twist: Vec<f64> = (0..n).map(|i| side_twist(a[i], a[(i + 1) % n], b[i], b[(i + 1) % n])).collect();\n",
         """        let h = (heights[k + 1] - heights[k]).abs();
        let twist: Vec<f64> = (0..n).map(|i| {
            let j = (i + 1) % n;
            let (da, db, dc) = ([a[j][0] - a[i][0], a[j][1] - a[i][1]], [b[j][0] - b[i][0], b[j][1] - b[i][1]], [b[i][0] - a[i][0], b[i][1] - a[i][1]]);
            let normal = (h * h * (da[0] * da[0] + da[1] * da[1]) + (da[0] * dc[1] - da[1] * dc[0]).powi(2)).sqrt();
            let across = (h * (da[0] * db[1] - da[1] * db[0])).abs();
            if normal > 0. { across / normal } else { 0. }
        }).collect();
"""),
        ("Ok(joined_rings(loops, &vec![false; loops.len()], stop)?.rings)", "Ok(joined_rings(loops, &vec![false; loops.len()], &vec![0.; loops.len()], stop)?.rings)"),
        ("Ok(joined_rings(&outlines.loops, &outlines.straight, stop)?.rings)", "Ok(joined_rings(&outlines.loops, &outlines.straight, &outlines.heights, stop)?.rings)"),
        ("let Joined { rings: matched, least_bands, corner } = joined_rings(loops, straight, stop)?;", "let Joined { rings: matched, least_bands, corner } = joined_rings(loops, straight, heights, stop)?;"),
    ])
print('took out', which)
