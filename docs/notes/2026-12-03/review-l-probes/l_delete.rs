
// ---- review L delete4 probes (throw-away) ----
fn l_box(d: &mut Document, w: f64, at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, crate::Shape::Box { width: w, height: w, depth: w });
    d.set_position(b, at);
    d.set_rotation(b, [0.; 3]);
    b
}
fn l_vol(d: &Document, id: ItemId) -> Option<f64> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id)?, std::time::Duration::from_secs(900)).ok().map(|m| m.volume)
}
/// Delete `del` as the window does (asked or not), print what was named, what went, the
/// receipt, dangling references, waits, root volumes, and the bytes after Undo.
fn l_delete(d: &mut Document, del: ItemId, alone: bool, tag: &str) {
    let json = d.to_json();
    let names: HashMap<ItemId, String> = d.items().iter().map(|i| (i.id, i.name.clone())).collect();
    let before_roots: Vec<(String, Option<f64>)> = d.roots().into_iter().filter(|r| r.is_body()).map(|r| (r.name.clone(), l_vol(d, r.id))).collect();
    let plan = d.delete_plan(&[del], &HashSet::new());
    let plan = match plan { Ok(p) => p, Err(e) => { println!("{tag}: plan refused: {e}"); return; } };
    let msg = if alone { d.delete_rows(&[del], &HashSet::new()).map(|r| r.1) }
        else if plan.asks() { d.delete_planned(&plan).map(|r| r.1) } else { d.delete_unasked(&[del], &HashSet::new()).map(|r| r.1) };
    let left: HashSet<_> = d.items().iter().map(|i| i.id).collect();
    let removed: Vec<_> = names.iter().filter(|(id, _)| !left.contains(id)).map(|(_, n)| n.clone()).collect();
    let mut dangling = vec![];
    for item in d.items() { for (k, o) in d.references_of(item.id) { if !left.contains(&o) { dangling.push(format!("{} {k:?}->{}", item.name, names[&o])); } } }
    let roots: Vec<(String, Option<f64>)> = d.roots().into_iter().filter(|r| r.is_body()).map(|r| (r.name.clone(), l_vol(d, r.id))).collect();
    let mut fails = vec![];
    for root in d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect::<Vec<_>>() {
        let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
        for (id, r) in &h.rows { if r.failure.is_some() || r.waiting_for.is_some() { fails.push(format!("{} failure={:?} waits={:?}", names.get(id).cloned().unwrap_or_default(), r.failure, r.waiting_for)); } }
    }
    let undo = d.undo() && d.to_json() == json;
    println!("{tag}: asks={} question={:?} alone={:?}\n  receipt={msg:?}\n  removed={removed:?}\n  roots before={before_roots:?}\n  roots after={roots:?}\n  dangling={dangling:?}\n  failures={fails:?}\n  undo same bytes={undo}", plan.asks(), plan.question(), plan.alone_label());
}

#[test]
fn l1_needs_body_by_hand() {
    // base 40 cube; slab 20 cube; maker 6 cube, all centred: inner = slab - maker = 7784; outer = 64000 - 7784 = 56216.
    for (tag, mode) in [("Cut-tool", CombineMode::Cut), ("Intersect-tool", CombineMode::Intersect)] {
        for alone in [false, true] {
            let mut d = Document::new();
            let base = l_box(&mut d, 40., [0.; 3]);
            let slab = l_box(&mut d, 20., [0.; 3]);
            let maker = l_box(&mut d, 6., [0.; 3]);
            let inner = d.combine(CombineMode::Cut, &[slab, maker]).unwrap();
            let outer = d.combine(mode, &[base, inner]).unwrap();
            println!("L1 {tag} alone={alone}: before outer={:?} (hand {})", l_vol(&d, outer), if mode == CombineMode::Cut { 56216. } else { 7784. });
            l_delete(&mut d, inner, alone, &format!("L1 {tag} alone={alone} delete inner Cut (hand after: {})", if mode == CombineMode::Cut { "56000 with the slab as tool" } else { "8000" }));
        }
    }
    // The tool's only feature: an Extrude-less case, a tool that is a Fillet on a box (a finish), and a tool that is a primitive Cut operand deleted.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let slab = l_box(&mut d, 20., [0.; 3]);
    let round = d.fillet(slab, 1., vec![[10., 10., 0.]]).unwrap();
    let outer = d.combine(CombineMode::Cut, &[base, round]).unwrap();
    println!("L1 finish-only-tool before outer={:?}", l_vol(&d, outer));
    l_delete(&mut d, round, false, "L1 the tool's only feature is a Fillet, deleted (hand after 56000)");
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let slab = l_box(&mut d, 20., [0.; 3]);
    let _outer = d.combine(CombineMode::Cut, &[base, slab]).unwrap();
    l_delete(&mut d, slab, false, "L1 the tool is a primitive with no feature, deleted");
}

#[test]
fn l2_seed_cells_built_by_hand() {
    // Seed by ToolBranch: a Mirror of the inner Cut, made before the outer Cut uses it.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let slab = l_box(&mut d, 10., [12., 0., 0.]);
    let maker = l_box(&mut d, 3., [12., 0., 0.]);
    let inner = d.combine(CombineMode::Cut, &[slab, maker]).unwrap();
    let mirror = d.mirror_with_mode(inner, Plane3::Yz, 0., true, false);
    println!("L2 seed-toolbranch mirror={mirror:?}");
    if let Some(m) = mirror {
        let outer = d.combine(CombineMode::Cut, &[base, m]);
        println!("L2 seed-toolbranch outer={outer:?} vol={:?} (hand 64000 - 2*(1000-27) = {})", outer.and_then(|o| l_vol(&d, o)), 64000. - 2. * 973.);
        l_delete(&mut d, inner, false, "L2 Seed by ToolBranch: delete the inner Cut (the Mirror's seed)");
    }
    // Seed by FinishBetween: Cut, Fillet on it, Mirror of the Fillet; delete the Cut.
    let mut d = Document::new();
    let base = l_box(&mut d, 20., [15., 0., 0.]);
    let maker = l_box(&mut d, 4., [15., 10., 0.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    let round = d.fillet(cut, 1., vec![[25., -10., 0.]]).unwrap();
    let mirror = d.mirror_with_mode(round, Plane3::Yz, 0., true, false);
    println!("L2 seed-finish mirror={mirror:?} vol={:?}", mirror.and_then(|m| l_vol(&d, m)));
    l_delete(&mut d, cut, false, "L2 Seed by FinishBetween: delete the Cut under the mirrored Fillet");
}

#[test]
fn l3_routes_the_lists_lack() {
    // A pattern of a Mirror (two repeats at once) of a Cut; delete the Cut.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let maker = l_box(&mut d, 4., [10., 20., 5.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    let mirror = d.mirror_with_mode(cut, Plane3::Yz, 0., true, false).unwrap();
    let row = d.pattern(mirror, PatternKind::Linear { axis: crate::Axis::Z, spacing: 8., count: 2 });
    println!("L3 pattern-of-mirror row={row:?} vol={:?}", row.and_then(|r| l_vol(&d, r)));
    l_delete(&mut d, cut, false, "L3 pattern of a Mirror: delete the Cut");
    // A suppressed finish between.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let maker = l_box(&mut d, 4., [10., 20., 5.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    let round = d.fillet(cut, 1., vec![[20., 20., 0.]]).unwrap();
    d.set_suppressed(round, true);
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [2.; 2] }).unwrap();
    d.change(s, |i| {
        if let Kind::Sketch(sk) = &mut i.kind { sk.attachment = Some(Box::new(crate::SketchAttachment { target: round, grid: GRID, separate: true })); }
        i.pick_names = vec![Some(PickName::new(vec![face(maker)], "a face of the cutter".into()))];
    });
    l_delete(&mut d, cut, false, "L3 suppressed Fillet between, sketch on the maker's face: delete the Cut");
    // A Duplicate of a part: delete a row of the original.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let maker = l_box(&mut d, 4., [10., 20., 5.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    let copies = d.duplicate(&[cut]);
    println!("L3 duplicate copies={copies:?}");
    l_delete(&mut d, cut, false, "L3 duplicate: delete the original Cut");
    // A moved part: the Cut at the top is moved in the world, then deleted.
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let maker = l_box(&mut d, 4., [10., 20., 5.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    d.set_position(cut, [30., 0., 0.]);
    d.set_rotation(cut, [0., 30., 0.]);
    let w_base = d.world_matrix(base);
    l_delete(&mut d, cut, false, "L3 moved part: delete its top Cut");
    let _ = w_base;
}

#[test]
fn l4_moved_part_keeps_place() {
    let mut d = Document::new();
    let base = l_box(&mut d, 40., [0.; 3]);
    let maker = l_box(&mut d, 4., [10., 20., 5.]);
    let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
    d.set_position(cut, [30., 0., 0.]);
    d.set_rotation(cut, [0., 30., 0.]);
    let before = d.world_matrix(base);
    d.delete_unasked(&[cut], &HashSet::new()).ok();
    let plan = d.delete_plan(&[cut], &HashSet::new()).ok();
    let _ = plan;
    let after = d.item(base).map(|_| d.world_matrix(base));
    println!("L4 base world before={before:?}\nL4 base world after ={after:?}");
}
