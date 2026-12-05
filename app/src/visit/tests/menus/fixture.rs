use super::*;

#[derive(Clone, Copy, Debug)]
pub(in crate::visit::tests) enum From { Tool(Tool), Question(Tool), End }

pub(in crate::visit::tests) fn setup(from: From, open_tool: bool) -> (Cx, App, Vec<Target>) {
    let (mut cx, mut app, f) = crate::visit::tests::fixture();
    let hidden = app.s.doc.add(ShapeKind::Sphere);
    app.s.doc.set_visible(hidden, false);
    let part = app.s.doc.add(ShapeKind::Box);
    let suppressed = app.s.doc.fillet(part, 1., vec![]).unwrap();
    app.s.doc.set_suppressed(suppressed, true);
    match from {
        From::Tool(Tool::UsePick) => {
            app.s.doc.set_suppressed(f.fillet, true);
            app.pick_tree_row(&mut cx, f.fillet, false, false, false);
            if open_tool {
                open(&mut cx, &mut app, Tool::UsePick);
                let hit = PickedPart { body: f.fillet, part: Part::Edge(0), point: f.fillet_mesh.edge_info[0].middle, normal: [0.; 3] };
                app.command(&mut cx, Command::Part(Some(hit), false));
                assert_eq!(app.s.inputs().parts(), [hit]);
            }
        }
        From::Tool(tool) | From::Question(tool) => {
            select_control(&mut cx, &mut app, &f, controls(tool)[0]);
            if open_tool {
                open(&mut cx, &mut app, tool);
                if !matches!(from, From::Question(_)) && stages(tool).contains(&Stage::FirstPick) {
                    reach(&mut cx, &mut app, &f, tool, Stage::FirstPick);
                } else {
                    reach(&mut cx, &mut app, &f, tool, Stage::Question);
                }
            }
        }
        From::End => {
            let (id, _, _) = face_fields::stocked(&mut app, solid_model::CombineMode::Union);
            app.pick_tree_row(&mut cx, id, false, false, false);
            if open_tool { app.choose_field_value(&mut cx, id, live_id!(param0), "Up to Face".into()); }
        }
    }
    let targets = vec![Target::Row(f.fillet, false), Target::Row(f.fillet, true), Target::Row(f.profile, false),
        Target::Row(hidden, false), Target::Row(suppressed, false), Target::Part(top_face(&f)), Target::Part(edge(&f)),
        Target::ViewBody(f.body), Target::Space];
    (cx, app, targets)
}
