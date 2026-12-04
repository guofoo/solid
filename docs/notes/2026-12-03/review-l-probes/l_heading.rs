
/// L6: the whole part by its heading (Shift+Delete), while another part stands on its face and
/// projects its edge.
#[test]
fn l6_whole_part_by_heading_with_another_part_on_it() {
    for (tag, separate) in [("separate", true), ("joined", false)] {
        let mut d = Document::new();
        let base = l_box(&mut d, 40., [0.; 3]);
        let maker = l_box(&mut d, 4., [10., 20., 5.]);
        let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
        let s = d.add_sketch(Plane::Xz);
        d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [2.; 2] }).unwrap();
        d.change(s, |i| {
            if let Kind::Sketch(sk) = &mut i.kind {
                sk.attachment = Some(Box::new(crate::SketchAttachment { target: cut, grid: GRID, separate }));
                sk.projected_sources.insert(9, Some(cut));
                sk.part_curves.push((9, None));
            }
            i.pick_names = vec![Some(PickName::new(vec![face(base)], "a face".into())), edge(base, base)];
        });
        let e = raw(&mut d, "Extrude 9", Kind::Extrude { sketch: s, height: 3., both: false, draft: 0. });
        let json = d.to_json();
        let headings: HashSet<ItemId> = [cut].into_iter().collect();
        let plan = d.delete_plan(&[cut], &headings);
        match plan {
            Err(e) => println!("L6 {tag}: plan refused {e}"),
            Ok(plan) => {
                let names: HashMap<ItemId, String> = d.items().iter().map(|i| (i.id, i.name.clone())).collect();
                let msg = if plan.asks() { d.delete_planned(&plan).map(|r| r.1) } else { d.delete_unasked(&[cut], &headings).map(|r| r.1) };
                let left: HashSet<_> = d.items().iter().map(|i| i.id).collect();
                let removed: Vec<_> = names.iter().filter(|(id, _)| !left.contains(id)).map(|(_, n)| n.clone()).collect();
                let mut dangling = vec![];
                for item in d.items() { for (k, o) in d.references_of(item.id) { if !left.contains(&o) { dangling.push(format!("{} {k:?}->{}", item.name, names[&o])); } } }
                let sketch_now = d.item(s).and_then(|i| i.sketch().map(|sk| (sk.attachment.as_ref().map(|a| a.target), sk.projected_sources.clone())));
                println!("L6 {tag}: asks={} q={:?}\n  receipt={msg:?}\n  removed={removed:?} extrude stays={}\n  sketch now (attachment target, projections)={sketch_now:?}\n  dangling={dangling:?}\n  undo same bytes={}", plan.asks(), plan.question(), left.contains(&e), d.undo() && d.to_json() == json);
            }
        }
    }
}
