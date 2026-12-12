//! Review AO. The act that ends the chain owns the receipt, even when a tool follows.
use super::*;
use solid_model::{DrawRelation, LooseCurve, SketchPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    JoinReturn, JoinClick, Escape, ClickLast, Double, ClickClose, ReturnClose, TypedClose,
    ClickPoint, ReturnPoint, Finish, Coincident, Sweep, Rib, Hole,
}

impl End {
    const ALL: [Self; 15] = {
        use End::*;
        [JoinReturn, JoinClick, Escape, ClickLast, Double, ClickClose, ReturnClose, TypedClose,
            ClickPoint, ReturnPoint, Finish, Coincident, Sweep, Rib, Hole]
    };
}

fn enter(cx: &mut Cx, app: &mut App, size: &str, by_click: bool) {
    let pointer = [-41., -27.];
    hover(cx, app, pointer);
    type_in(cx, app, size);
    if by_click { press(cx, app, pointer, false); }
    else { return_in_field(cx, app, size); }
}

fn hold(doc: &mut Document, id: ItemId, start: P2, keep: Keep) {
    if keep == Keep::Both { return; }
    let a = doc.sketch_add_point(id, start, &[]).unwrap();
    let c = match keep {
        Keep::Neither => Constraint::Fix(a),
        Keep::Length => {
            let p = doc.sketch_add_point(id, [start[0], start[1] - 15.], &[]).unwrap();
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
            Constraint::VerticalPoints(a, p)
        }
        Keep::Angle => {
            // The start can move tangentially, with no change of length at this pose.
            // A centre at the target would turn the join into a click on an existing point.
            let center = [start[0] - 30., start[1] - 20.];
            let radius = 1300_f64.sqrt();
            let circle = doc.sketch_add_curve(id, LooseCurve::Circle { center: SketchPoint::At(center), radius }).unwrap();
            let p = doc.sketch_geometry(id).unwrap().curves[0].1.center().unwrap();
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
            doc.sketch_constrain(id, Constraint::Diameter(circle, 2. * radius)).unwrap();
            Constraint::PointOn(a, circle)
        }
        Keep::Both => unreachable!(),
    };
    doc.sketch_constrain(id, c).unwrap();
}

fn receipt_cell(target: Target, keep: Keep, act: End, square: bool) {
    let (mut cx, mut app, id) = open();
    let at = target.make(&mut app, id);
    let start = [at[0] - 30., at[1] - 20.];
    hold(&mut app.s.doc, id, start, keep);
    let other = [at[0] - 25., at[1] + 15.];
    match act {
        End::JoinReturn | End::JoinClick => {
            // A sketch point tied there ends the line at once.
            let tie = if target == Target::Origin { DrawRelation::Origin(0) } else {
                let on = app.s.on_curve_at(at, at, REACH, Snap::Grid).unwrap();
                app.s.part_snaps(&on)[0].draw_relation(&mut app.s.doc, id, 0).unwrap()
            };
            app.s.doc.sketch_add_point(id, at, &[tie]).unwrap();
        }
        End::ClickPoint | End::ReturnPoint | End::Hole => {
            app.s.doc.sketch_add_point(id, other, &[]).unwrap();
        }
        _ => {}
    }
    click(&mut cx, &mut app, start);
    enter(&mut cx, &mut app, "36.0555 33.69", act == End::JoinClick);
    assert!(status(&cx, &app).contains("Joined at"), "{}", status(&cx, &app));
    match act {
        End::JoinReturn | End::JoinClick => {}
        End::Escape => { app.sketch_key(&mut cx, KeyCode::Escape, false); }
        End::ClickLast => { click(&mut cx, &mut app, at); }
        End::Double => { press(&mut cx, &mut app, [-41., -27.], true); }
        End::ClickClose | End::ReturnClose => {
            if square { enter(&mut cx, &mut app, "30 180", false); }
            else { click(&mut cx, &mut app, other); }
            if act == End::ClickClose { click(&mut cx, &mut app, start); }
            else { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
        }
        End::TypedClose => {
            click(&mut cx, &mut app, [start[0], start[1] + 12.]);
            enter(&mut cx, &mut app, "12 270", false);
        }
        End::ClickPoint => { click(&mut cx, &mut app, other); }
        End::ReturnPoint => { enter(&mut cx, &mut app, "29.1547594742265 149.03624346792648", false); }
        End::Finish => { app.command(&mut cx, Command::Sketch(SketchCommand::Finish)); }
        End::Coincident => { app.command(&mut cx, Command::Sketch(SketchCommand::Constrain(Coincident))); }
        End::Sweep | End::Rib => {
            let tool = if act == End::Sweep { crate::sections::Sections::Sweep } else { crate::sections::Sections::Rib };
            app.command(&mut cx, Command::Sketch(SketchCommand::Sections(tool)));
        }
        End::Hole => { app.command(&mut cx, Command::Finish(crate::finish::Finish::Hole)); }
    }
    let receipt = status(&cx, &app);
    assert!(!in_progress(&app), "{receipt}");
    let doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    let closed = matches!(act, End::ClickClose | End::ReturnClose | End::TypedClose);
    assert_eq!(!sk.outlines.is_empty(), closed, "{receipt} {g:?}");
    let (line, _) = g.curves.iter().find(|(k, c)| !sk.is_construction(*k) && c.ends().is_some()).expect("joined side");
    let length = g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(k, _) if k == line));
    let angle = g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(_, k, _) if k == line));
    let expected = if square && keep == Keep::Both { Keep::Length } else { keep };
    let (sizes, words) = match expected {
        Keep::Both => ((true, true), ""),
        Keep::Length => ((true, false), "The angle follows from the join and was not added"),
        Keep::Angle => ((false, true), "The length follows from the join and was not added"),
        Keep::Neither => ((false, false), "The length and angle follow from the join and were not added"),
    };
    assert_eq!((length, angle), sizes, "{receipt} {g:?}");
    assert!(receipt.contains(words), "{receipt}");
    assert_eq!(receipt.matches("not added").count(), usize::from(!words.is_empty()), "{receipt}");
}

#[test]
fn joined_receipts_by_exit() {
    let mut failed = vec![];
    let mut cells = 0;
    for target in [Target::Origin, Target::Part] {
        for act in End::ALL {
            for keep in [Keep::Both, Keep::Length, Keep::Angle, Keep::Neither] {
                for square in [false, true] {
                    if square && !(act == End::ClickClose && matches!(keep, Keep::Both | Keep::Neither)) { continue; }
                    cells += 1;
                    if std::panic::catch_unwind(|| receipt_cell(target, keep, act, square)).is_err() {
                        failed.push((target, act, keep, square));
                    }
                }
            }
        }
    }
    eprintln!("{cells} receipt cells, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}
