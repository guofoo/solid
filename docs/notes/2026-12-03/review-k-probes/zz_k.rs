//! Review K throw-away: cells one step to the side of the visit table. Copied to
//! app/src/visit/tests/zz_k.rs with `mod zz_k;` appended to app/src/visit/tests.rs; both removed.
use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file};

/// The second document: four rows with ids 1 to 4 (two boxes, a sphere, a cylinder).
fn other_file(folder: &TempPlace) -> (std::path::PathBuf, String) {
    let mut d = Document::new();
    for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box] {
        let id = d.add(kind);
        d.set_position(id, [id as f64 * 50., 0., 0.]);
    }
    let path = folder.join("other.solid");
    d.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    (path, text)
}

fn names(doc: &Document) -> Vec<String> { doc.items().iter().map(|i| format!("{}:{}", i.id, i.name)).collect() }

#[test]
fn zz_k_a_document_replaced_while_a_tool_is_open() {
    for (tool, stage) in [(Tool::Fillet, Stage::FirstPick), (Tool::Plane, Stage::Question), (Tool::Mirror, Stage::Question),
                          (Tool::RevolveCut, Stage::Question), (Tool::UsePick, Stage::FirstPick), (Tool::Edges, Stage::FirstPick)] {
        for &control in controls(tool).iter().chain(if matches!(tool, Tool::UsePick | Tool::Edges) { [].iter() } else { [Control::Body].iter() }) {
            for how in ["open", "new"] {
                let folder = TempPlace::new("zz-k-open");
                let (path, original) = other_file(&folder);
                let (mut cx, mut app, f) = fixture();
                select_control(&mut cx, &mut app, &f, control);
                let before_sel = app.s.selection.clone();
                open(&mut cx, &mut app, tool);
                reach(&mut cx, &mut app, &f, tool, stage);
                let visit_open = app.s.visit.is_some();
                match how {
                    "open" => {
                        app.open_from(&mut cx, path.clone());
                        if app.s.confirm_discard.is_some() { app.command(&mut cx, Command::Discard(Discard::Open)); }
                        wait_for_file(&mut cx, &mut app);
                    }
                    _ => {
                        app.command(&mut cx, Command::Discard(Discard::New));
                        if app.s.confirm_discard.is_some() { app.command(&mut cx, Command::Discard(Discard::New)); }
                        // Make four rows in the new document, as a person would.
                        for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box] {
                            let id = app.s.doc.add(kind);
                            app.s.doc.set_position(id, [id as f64 * 50., 0., 0.]);
                        }
                        app.document_changed(&mut cx);
                        app.s.selection.clear();
                        app.s.picks.clear();
                    }
                }
                let opened = app.s.doc.to_json();
                let sel_after_replace = app.s.selection.clone();
                let visit_after = app.s.visit.is_some();
                app.command(&mut cx, Command::Delete);
                let q = app.s.delete_question.as_ref().map(|q| q.question().to_string());
                if q.is_some() { app.command(&mut cx, Command::Delete); }
                let after = app.s.doc.to_json();
                let lost: Vec<_> = Document::from_json(&opened).unwrap().items().iter().map(|i| i.id).filter(|id| app.s.doc.item(*id).is_none()).collect();
                println!("ZZK {tool:?}/{stage:?} control {control:?} [{how}]: visit open {visit_open} -> after replace {visit_after}; selection before tool {before_sel:?}, after replace {sel_after_replace:?}; Delete question {q:?}; removed from the new document {lost:?} {}",
                    if opened == after { "UNCHANGED" } else { "CHANGED" });
                let _ = &original;
            }
        }
    }
    let _ = names;
}

/// The "already open in another copy of Solid" bar is answered by its button, not a command:
/// a tool opened while the bar stands is still open when the other document arrives.
#[test]
fn zz_k_open_anyway_while_a_tool_is_open() {
    for (tool, stage, control) in [(Tool::Fillet, Stage::FirstPick, Control::BodyFace), (Tool::Plane, Stage::Question, Control::Body),
                                   (Tool::Fillet, Stage::FirstPick, Control::None), (Tool::Edges, Stage::FirstPick, Control::FilletRow)] {
        let folder = TempPlace::new("zz-k-anyway");
        let (path, _) = other_file(&folder);
        let (mut cx, mut app, f) = fixture();
        // The person asked to open the other file and was told it is open elsewhere.
        app.s.open_elsewhere = Some((path.clone(), Elsewhere::Open(path.clone())));
        select_control(&mut cx, &mut app, &f, control);
        open(&mut cx, &mut app, tool);
        reach(&mut cx, &mut app, &f, tool, stage);
        let tool_open = app.s.visit.is_some();
        app.answer_open_elsewhere(&mut cx, true);
        if app.s.confirm_discard.is_some() { println!("ZZK2 asks to discard"); }
        wait_for_file(&mut cx, &mut app);
        let opened = app.s.doc.to_json();
        let shown = app.s.selection.clone();
        app.command(&mut cx, Command::Delete);
        let q = app.s.delete_question.as_ref().map(|q| q.question().to_string());
        let lost: Vec<_> = Document::from_json(&opened).unwrap().items().iter().map(|i| i.id).filter(|id| app.s.doc.item(*id).is_none()).collect();
        println!("ZZK2 {tool:?}/{stage:?} control {control:?}: tool open when Open Anyway pressed {tool_open}; opened {} rows, selection shown {shown:?}; Delete: question {q:?}, removed {lost:?}; status {:?}",
            Document::from_json(&opened).unwrap().items().len(), app.ui.label(&cx, ids!(status)).text());
    }
}
