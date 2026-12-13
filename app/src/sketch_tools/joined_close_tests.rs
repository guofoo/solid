use super::*;
use crate::sketch_tools::relations::PROBES;

fn joined_close(act: End, held_x: bool, extra: usize) {
    let (mut cx, mut app, id) = open();
    let start = [-30., -20.];
    if held_x {
        // The start slides vertically. The 10 mm return then follows from the
        // close. Joining this point also brings its other free points along.
        hold(&mut app.s.doc, id, start, Keep::Length);
        let mut prev = app.s.doc.sketch_geometry(id).unwrap().points[0].0;
        for i in 1..=extra {
            let p = app.s.doc.sketch_add_point(id, [-30. - 5. * i as f64, -20.], &[]).unwrap();
            app.s.doc.sketch_constrain(id, Constraint::HorizontalPoints(prev, p)).unwrap();
            prev = p;
        }
    }
    click(&mut cx, &mut app, start);
    enter(&mut cx, &mut app, "36.0555 33.69", false);
    settle(&mut cx, &mut app);
    assert!(status(&cx, &app).contains("Joined at (0, 0)"), "{}", status(&cx, &app));
    for size in ["40 180", "8 270", "10 0"] { enter(&mut cx, &mut app, size, false); }
    hover(&mut cx, &mut app, start);
    PROBES.set(0);
    match act {
        End::ClickClose => { press(&mut cx, &mut app, start, false); }
        End::ReturnClose => { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
        End::TypedClose => {
            type_in(&mut cx, &mut app, "12");
            return_in_field(&mut cx, &mut app, "12");
        }
        _ => unreachable!(),
    }
    let worker = app.dimension_edit.is_some();
    settle(&mut cx, &mut app);
    let probes = if worker { drawing(&app).worker_probes } else { PROBES.get() };
    let receipt = status(&cx, &app);
    let mut doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    eprintln!("{act:?} held_x={held_x} extra={extra} probes={probes} {receipt}");
    assert_eq!(crate::features::sketch(&doc, id).unwrap().outlines.len(), 1, "{receipt}");
    let corners = [start, [0.,0.], [-40.,0.], [-40.,-8.], [-30.,-8.], start];
    for (i, pair) in corners.windows(2).enumerate() {
        let (a,b) = g.curves[i].1.ends().unwrap();
        let same = |p, at| near(crate::dimensions::lookup(&g.points,p).unwrap(), at, 0.0005);
        assert!(same(a,pair[0]) && same(b,pair[1]) || same(a,pair[1]) && same(b,pair[0]), "{i} {g:?}");
    }
    // ClickClose ties the new start to the sliding point. Both are free
    // before sizing the joined side, as are the other points on its level.
    let over = extra + 2 > 32;
    let trade = held_x && !over;
    if extra != 0 { assert_eq!(probes, if over { 0 } else { 2 * (extra + 2) }); }
    assert_eq!(receipt.contains("was not squared"), over, "{receipt}");
    assert_eq!(receipt.contains("10 mm, follows from the close and was not added"), trade, "{receipt}");
    assert!(receipt.contains("The angle follows from the join and was not added"), "{receipt}");
    let kept = |c| g.constraints.iter().any(|&(_,r)| r == c);
    assert!(kept(Constraint::Length(2,40.)) && kept(Constraint::Length(3,8.)));
    assert_eq!(kept(Constraint::Length(4,10.)), !trade);
    assert_eq!(kept(Constraint::Vertical(5)), !over);
    assert!(kept(Constraint::Horizontal(2)) && kept(Constraint::Vertical(3)) && kept(Constraint::Horizontal(4)));
    assert!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Length(1,v) if (*v-1300_f64.sqrt()).abs()<1e-6)));
    assert!(!g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Angle(..))));
    if extra != 0 { return; }
    let feature = doc.extrude(id, 10.).unwrap();
    let body = MeshEngine::new().build_within(&doc.tagged_solid_of(feature).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    let hand = (30. * 20. / 2. + 10. * 8.) * 10.;
    eprintln!("volume {} hand {hand}", body.volume);
    assert!(body.exact && (body.volume-hand).abs()<0.0005, "{}", body.volume);
}

#[test]
fn joined_closes() {
    for act in [End::ClickClose, End::ReturnClose, End::TypedClose] {
        for held in [false, true] { joined_close(act, held, 0); }
    }
}

#[test]
fn joined_budget() {
    for n in [30,31] { joined_close(End::ClickClose, true, n); }
}

#[test]
fn joined_order() {
    // The wire is walked backwards along the two added lines. The storage
    // order still starts just past the legs and precedes the heading guide.
    let (mut cx, mut app, id) = open();
    legs(&mut cx, &mut app);
    enter(&mut cx, &mut app, "18.027756377319946 33.69006752597977", false);
    enter(&mut cx, &mut app, "18.02775 33.69", false);
    let doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    assert_eq!(sk.outlines[0].1, [1, 2, 4, 3]);
    assert_eq!(g.curves[2].1.ends(), Some((4,1)));
    assert_eq!(g.curves[3].1.ends(), Some((3,4)));
    assert!(sk.is_construction(g.curves[4].0));
}
