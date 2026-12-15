//! N-382. Deliver window events with the worker mailboxes held. A button action is the
//! platform's action, including the group around a portal row's name. Only Makepad's
//! private tap count is supplied for that button.
use super::*;
use crate::answer_gate::{Answer as Mail, AnswerGate, ANSWERS};
use crate::tests::{worker_notice, widget_tree_without_a_window};
use Entry::*;
use Answer::*;
use Order::*;

choices!(Order, Before, During, After, Preview, OldAnswer, Recovery, Selection, File, Escape, Twice);
const GUIDE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked");
const ROLLED: &str = include_str!("../../../docs/notes/2026-12-14/review-bh-evidence/rollback-input.solid.unchecked");
const FACE: &str = include_str!("../../../docs/notes/2026-12-05/review-t-work/face-click.solid");
const WAIT: &str = "Checking support edges for Sketch 3. Esc cancels";

fn fixture(way: Entry, outcome: Answer) -> (Document, ItemId, ItemId) {
    if outcome == Waiting {
        // The face of a failed Fillet becomes available through recovery of its Box.
        let text = FACE.replace("\"next_id\": 3", "\"next_id\": 4")
            .replace("\"body\":1", "\"body\":3")
            .replacen("\"position\": [0.0, 5.0, 0.0]", "\"position\": [0.0, 0.0, 0.0]", 1)
            .replace("\"id\": 2,\n      \"name\": \"Sketch 1\"", r#""id":3,"name":"Fillet 1","fillet":{"source":1,"radius":20.0,"edges":[[0,5,30]]},"suppressed":false,"position":[0,5,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},{"id": 2, "name": "Sketch 1""#);
        let mut doc = Document::from_json(&text).unwrap();
        doc.rename(2, "Sketch 3");
        doc.sketch_add_point(2, [0., 0.], &[]).unwrap();
        let parent = if way == Points {
            doc.hole_at_sketch_points_from(3, 2, Default::default(), 3., None, None).unwrap()
        } else if way == FeatureMenu {
            doc.sketch_add(2, solid_engine::Outline::Rect { center: [0.,0.], size: [4.,4.] }).unwrap();
            doc.extrude(2, 3.).unwrap()
        } else { 3 };
        return (doc, 2, parent);
    }
    let mut d = if way == Points {
        let (body, _) = GUIDE.rsplit_once(", {\"id\": 7, \"name\": \"Extrude 3\"").unwrap();
        Document::from_json(&format!("{body}]}}")).unwrap()
    } else { Document::from_json(if outcome == Rolled { ROLLED } else { GUIDE }).unwrap() };
    if outcome == Lost {
        assert!(d.sketch_remove(1, 1));
        d.sketch_add(1, solid_engine::Outline::Circle { center: [0., 0.], radius: 60. }).unwrap();
    }
    if outcome == Free {
        d.release_part_edge(6, 5).unwrap();
        d.release_part_edge(6, 6).unwrap();
        assert!(!d.sketch_has_support(6));
    }
    let parent = if way == Points {
        d.sketch_add_point(6, [-20., 0.], &[]).unwrap();
        d.hole_at_sketch_points_from(5, 6, Default::default(), 3., None, None).unwrap()
    } else { 7 };
    (Document::from_json(&d.to_json()).unwrap(), 6, parent)
}

fn draw(app: &mut App, cx: &mut Cx) {
    for w in cx.windows.id_iter().collect::<Vec<_>>() {
        cx.windows[w].window_geom.inner_size = dvec2(1400.,900.);
        cx.windows[w].window_geom.dpi_factor = 1.;
    }
    cx.redraw_all();
    let draw = Event::Draw(std::mem::take(&mut cx.new_draw_event));
    app.handle_event(cx, &draw);
}

fn actions(app: &mut App, cx: &mut Cx, emit: impl FnOnce(&mut Cx)) {
    let actions = cx.capture_actions(emit);
    app.handle_event(cx, &Event::Actions(actions));
}

fn button(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let uid = app.ui.button(cx, path).widget_uid();
    actions(app, cx, |cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
}

fn row(app: &mut App, cx: &mut Cx, id: ItemId, taps: u32) {
    let tree = app.ui.object_list(cx, ids!(object_list));
    let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i)==Some((id,false))).unwrap();
    let uid = tree.portal_list(cx, ids!(list)).widget_uid();
    actions(app,cx, |cx| cx.widget_action(uid, PortalListAction::ItemClicked {
        item_id:Some(index), abs:Default::default(), taps, modifiers:Default::default()
    }));
}

fn request(app: &mut App, cx: &mut Cx, way: Entry, id: ItemId, parent: ItemId) {
    match way {
        Toolbar => { row(app,cx,id,1); button(app,cx,ids!(edit_sketch)); }
        Row => row(app,cx,id,2),
        Name => {
            draw(app,cx);
            let tree = app.ui.object_list(cx, ids!(object_list));
            let list = tree.portal_list(cx,ids!(list));
            let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i)==Some((id,false))).unwrap();
            let (_, widget) = list.get_item(index).expect("drawn sketch row");
            let uid = widget.button(cx,ids!(name)).widget_uid();
            tree.second_name_press(id);
            actions(app,cx, |cx| cx.group_widget_actions(list.widget_uid(), widget.widget_uid(), |cx| {
                cx.widget_action(uid, ButtonAction::Clicked(Default::default()))
            }));
        }
        SketchMenu | FeatureMenu => {
            let target = if way==SketchMenu { id } else { parent };
            let tree = app.ui.object_list(cx, ids!(object_list));
            let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i)==Some((target,false))).unwrap();
            let uid = tree.portal_list(cx,ids!(list)).widget_uid();
            actions(app,cx,|cx| cx.widget_action(uid,PortalListAction::ItemContextMenu { item_id:index, abs:dvec2(60.,210.) }));
            let menu = app.ui.widget(cx,ids!(tree_menu));
            let edit = menu.borrow::<tree_menu::TreeMenu>().unwrap().edit_index();
            actions(app,cx,|cx|cx.widget_action(menu.widget_uid(), tree_menu::MenuAction::Chosen(edit)));
        }
        Points => { row(app,cx,parent,1); button(app,cx,ids!(hole_points)); }
    }
}

fn wait(app: &mut App, kind: Mail) {
    let end = std::time::Instant::now()+worker_failures::GATE_WAIT;
    while app.s.gate_has_all(kind)==Some(false) {
        assert!(std::time::Instant::now()<end,"waiting for {kind:?} answers");
        worker_notice::wait(end,format_args!("all {kind:?} answers for entry"));
    }
}

fn settle(app: &mut App, cx: &mut Cx) {
    for kind in ANSWERS {app.s.gate_release(kind);}
    app.handle_event(cx,&Event::Signal);
    crate::refresh::tests::round(app,cx);
    app.handle_event(cx,&Event::Signal);
}

fn mouse(app: &mut App, cx: &mut Cx, down: bool) {
    let window_id = app.ui.window(cx,ids!(main_window)).window_id().unwrap();
    let abs=dvec2(540.,410.);
    let button=MouseButton::PRIMARY;
    let event=if down {Event::MouseDown(MouseDownEvent {
        abs,button,window_id,modifiers:Default::default(),handled:std::cell::Cell::new(app.ui.widget(cx,ids!(viewport)).area()),time:1.,
    })} else {Event::MouseUp(MouseUpEvent {abs,button,window_id,modifiers:Default::default(),time:1.1})};
    app.handle_event(cx,&event);
}

fn part(app:&App,cx:&Cx) -> bool {
    app.s.editor.is_none() && !app.ui.view(cx,ids!(sketch_bar)).visible()
}

struct Projection;
impl dimensions::Projects for Projection {
    fn project(&self, p: [f64; 2]) -> Option<[f64; 2]> { Some([400. + p[0] * 4., 400. - p[1] * 4.]) }
    fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> { Some(([(at[0] - 400.) / 4., (400. - at[1]) / 4.], 2.)) }
}

fn cell(way:Entry, outcome:Answer, order:Order) {
    let (doc,id,parent)=fixture(way,outcome);
    let (mut cx,mut app)=widget_tree_without_a_window();
    app.s.doc=doc;
    app.s.worker=Some(display_worker());
    app.s.gate=Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    if outcome==Rolled {
        row(&mut app,&mut cx,if way==Points {parent} else {8},1);
        assert!(app.command(&mut cx,Command::RollBack));
        assert!(app.s.rolled_rows().contains(&id));
    }
    if order==Before {settle(&mut app,&mut cx);}
    if order==OldAnswer {
        wait(&mut app,Mail::Nested);
        app.s.doc.rename(1,"Upstream");
        app.document_changed(&mut cx);
    }
    request(&mut app,&mut cx,way,id,parent);
    if outcome==Rolled {
        assert!(part(&app,&cx) && app.status_text().to_lowercase().contains("roll forward"),"rolled: {}",app.status_text());
        return;
    }
    if order!=Before {
        assert!(part(&app,&cx) && app.status_text().contains(WAIT),"waiting: {}",app.status_text());
        match order {
            During => {
                mouse(&mut app,&mut cx,true);
                settle(&mut app,&mut cx);
                assert!(part(&app,&cx),"opened under a press");
                mouse(&mut app,&mut cx,false);
            }
            Preview | OldAnswer => {
                wait(&mut app,Mail::Nested);
                if order==Preview {
                    app.s.gate.as_mut().unwrap().withheld.insert(id);
                    app.s.gate_release(Mail::Nested);
                } else {app.s.gate_release_some(Mail::Nested,1);}
                app.handle_event(&mut cx,&Event::Signal);
                assert!(part(&app,&cx) && app.status_text().contains(WAIT),"early reply");
                app.s.gate.as_mut().unwrap().withheld.clear();
            }
            Recovery => {
                wait(&mut app,Mail::Nested);
                app.s.gate_release(Mail::Nested);
                app.handle_event(&mut cx,&Event::Signal);
                assert!(part(&app,&cx),"opened on raw failure");
            }
            Selection | File | Escape => {
                let why = match order {
                    Selection => {row(&mut app,&mut cx,1,1); "selection changed"}
                    File => {
                        app.replace_document(&mut cx,Document::from_json(GUIDE).unwrap());
                        app.document_changed(&mut cx);
                        app.handle_event(&mut cx,&Event::Signal);
                        "document changed"
                    }
                    Escape => {
                        app.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:1.}));
                        "Edit Sketch cancelled"
                    }
                    _=>unreachable!()
                };
                assert!(part(&app,&cx) && app.status_text().contains(why),"cancel: {}",app.status_text());
                settle(&mut app,&mut cx);
                assert!(part(&app,&cx),"opened after cancellation");
                return;
            }
            Twice => {
                let job=app.s.nested_builds.revision;
                button(&mut app,&mut cx,ids!(edit_sketch));
                assert_eq!(app.s.nested_builds.revision,job);
                assert!(part(&app,&cx) && app.status_text().contains(WAIT));
            }
            After=>{}
            Before=>unreachable!()
        }
        settle(&mut app,&mut cx);
    }
    assert!(app.ui.view(&cx,ids!(sketch_bar)).visible() && app.s.editor.as_ref().map(|e| e.id)==Some(id),"open: {}",app.status_text());
    assert!(!app.status_text().contains(WAIT));
    assert!(app.s.unchecked_editor().is_none());
    if outcome==Lost {assert!(app.s.build_failure(id).is_some());}
    if outcome==Waiting {assert!(app.s.history.omitted_items().contains(&3));assert!(app.s.display_pose(id).is_some());}
    if outcome!=Solved {return}
    let point=|d:&Document| dimensions::lookup(&d.sketch_geometry(id).unwrap().points,2).unwrap()[0];
    let pose=app.s.display_geometry(id).unwrap();
    assert_eq!(dimensions::lookup(&pose.points,2).unwrap()[0],22.5);
    let mut captions=Vec::new();
    app.ui.widget(&cx,ids!(constraint_rows)).children(&mut |_,w|captions.push(w.text()));
    assert!(captions.iter().any(|w|w.contains("100 mm (reference)")),"{captions:?}");
    if matches!(order,During|After|Twice|OldAnswer) {
        use dimensions::Pick;
        let diameter=matches!(order,During|Twice);
        if diameter {button(&mut app,&mut cx,ids!(sketch_dimension));}
        let second=if diameter {Pick::Curve(7)} else {Pick::Datum(solid_model::SketchDatum::VerticalAxis)};
        app.s.editor.as_mut().unwrap().picked=vec![Pick::Point(2),second];
        let old=features::sketch(&app.s.doc,id).unwrap().constraints.clone();
        if diameter {
            let at=dimensions::Projects::project(&Projection,[-40.,-30.]).unwrap();
            app.sketch_pick(&mut cx,at,None,false,false,&Projection);
        } else {button(&mut app,&mut cx,ids!(sketch_dimension));}
        let saved=Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
        let value=features::sketch(&saved,id).unwrap().constraints.iter()
            .filter(|(key,_)| !old.iter().any(|(k,_)| k==key)).find_map(|(_,c)| dimensions::value(*c));
        assert_eq!(value,Some(if diameter {75.} else {22.5}),"{}",app.status_text());
        return;
    }
    let editor=app.s.editor.as_mut().unwrap();
    editor.picked=vec![dimensions::Pick::Curve(5)];
    button(&mut app,&mut cx,ids!(release_edge));
    let saved=Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
    assert_eq!(point(&saved),22.5);
    assert!(!features::sketch(&saved,id).unwrap().is_part_curve(5));
    button(&mut app,&mut cx,ids!(finish_sketch));
    settle(&mut app,&mut cx);
    if way!=Points {assert!((app.s.bodies[&7].mesh.volume-3600.).abs()<1e-6);}
}

#[test]
fn entry_by_answer_by_input_order() {
    let mut total=0;
    let mut made=0;
    let mut red=Vec::new();
    for &way in Entry::ALL { for &answer in Answer::ALL { for &order in Order::ALL {
        total+=1;
        let applies=match answer {
            Free | Rolled => order==Before,
            Solved | Lost => order!=Recovery,
            Waiting => order==Recovery,
        };
        if !applies {continue}
        made+=1;
        if std::panic::catch_unwind(||cell(way,answer,order)).is_err() {
            eprintln!("RED {way:?} {answer:?} {order:?}");
            red.push((way,answer,order));
        }
    }}}
    eprintln!("entry table: {total} combinations, {made} applicable, {} red",red.len());
    assert_eq!((total,made),(300,126));
    assert!(red.is_empty(),"{red:?}");
}
