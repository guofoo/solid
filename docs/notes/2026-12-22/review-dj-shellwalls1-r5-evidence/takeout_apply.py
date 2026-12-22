import sys, os

R = '/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/'
E = 'crates/engine/src/'

T = {
    # 5 from round 5
    'pattern': (
        E + 'mesh_engine.rs',
        [
            ("            picks.spread.moved(&body, (1..*count).map(|i| {",
             "            if false { picks.spread.moved(&body, (1..0).map(|i| {"),
            ("                (placement_matrix(at, rotate), rotate != [0.; 3])\n            }));",
             "                (placement_matrix(at, rotate), rotate != [0.; 3])\n            })); }"),
        ],
    ),
    'stock_frame': (
        E + 'mesh_engine.rs',
        [
            ("    count_moves(graph, engine, spread, &taken, stop)?;", "    let _ = &taken;"),
            ("    count_moves(graph, engine, spread, &[(joined, placement_matrix(origin, [0.; 3]), false)], stop)?;", ""),
        ],
    ),
    'exact_size': (
        E + 'exact.rs',
        [
            ("    sum.iter().copied().fold(0., f64::max)\n}",
             "    let size = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();\n    sum.iter().copied().fold(0., f64::max) + 4. * f64::EPSILON * size\n}"),
        ],
    ),
    'exact_path': (
        E + 'exact.rs',
        [
            (".map(|&i| sum[i]).fold(0., f64::max);", ".map(|&i| sum[i]).sum::<f64>();"),
        ],
    ),
    'walls_text': (
        'app/src/mass_properties/about/walls.rs',
        [
            ("            let written: Vec<f64> = note.split_once(\"centre (\").map_or(\"\", |x| x.1)\n                .split([' ', ')', ',']).filter_map(|v| v.parse::<f64>().ok()).collect();",
             "            let written: Vec<f64> = doubt.iter().map(|(c, _)| c.shown()).collect();"),
        ],
    ),
    # 7 from round 4
    'size_f32': (
        E + 'digits.rs',
        [
            ("        let [lo, hi] = self.bounds();\n        (0..3)",
             "        let [lo, hi] = self.exact_bounds.unwrap_or_else(|| [self.min, self.max].map(|p| p.map(f64::from)));\n        (0..3)"),
        ],
    ),
    'exact_moved': (
        E + 'exact.rs',
        [
            ("mesh.fitted.standing = moved_through(&steps, [lo, hi]);",
             "mesh.fitted.standing = 0. * moved_through(&steps, [lo, hi]);"),
        ],
    ),
    'mirror': (
        E + 'mesh_engine.rs',
        [
            ("            if center[k] != 0. {", "            if false {"),
        ],
    ),
    'moved_all': (
        E + 'finish_spread.rs',
        [
            ("        if body.triangle_count() == 0 {\n            return;\n        }\n        let bounds = body.bounding_box();",
             "        if body.triangle_count() == 0 || true {\n            return;\n        }\n        let bounds = body.bounding_box();"),
        ],
    ),
    'join_noise': (
        E + 'mesh_engine.rs',
        [
            ("check_volume_with_noise(mode, stock, &tool_volumes, result, 1e-12 * abs_sum)",
             "check_volume_with_noise(mode, stock, &tool_volumes, result, 0. * abs_sum)"),
        ],
    ),
    'cells': (
        E + 'shell/direct/cells.rs',
        [
            ("    let slack = 16. * f64::EPSILON * reach;",
             "    let slack = 0. * f64::EPSILON * reach;"),
        ],
    ),
    'world_centre': (
        'app/src/mass_properties.rs',
        [
            ("let error = self.centre.1 + f64::EPSILON * (point[i].abs() + 4. * reach);",
             "let error = self.centre.1;"),
        ],
    ),
}

mode = sys.argv[1] # apply or restore
name = sys.argv[2]
rel, reps = T[name]
path = R + rel
bak = f'/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/bak_{name}'
if mode == 'apply':
    s = open(path).read()
    open(bak, 'w').write(s)
    for a, b in reps:
        assert s.count(a) == 1, f"{name}: target not unique ({s.count(a)}): {a!r}"
        s = s.replace(a, b)
    open(path, 'w').write(s)
    print(f"APPLIED {name} to {rel}")
elif mode == 'restore':
    s = open(bak).read()
    open(path, 'w').write(s)
    os.utime(path, None)
    os.remove(bak)
    print(f"RESTORED {name} to {rel}")
