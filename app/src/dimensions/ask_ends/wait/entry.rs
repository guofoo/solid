//! N-453. Each side of Edit Sketch sees just one kind of wait.
use super::*;
use crate::dimensions::ask_table::{double_click_length_1, release_all, GUIDE, GUIDE_SKETCH};
use crate::editor_entry::Entry;
use press::input::Input;

fn other_row(w: &Win, id: ItemId, way: Entry) -> DVec2 {
    let tree = w.app.ui.object_list(&w.cx, ids!(object_list));
    let index = (0..w.app.s.tree_rows().len())
        .find(|&i| tree.target(i) == Some((id, false)))
        .unwrap();
    let (_, row) = tree.portal_list(&w.cx, ids!(list)).get_item(index).unwrap();

    let at = if way == Entry::Name {
        row.button(&w.cx, ids!(name)).area().rect(&w.cx).center()
    } else {
        row.widget(&w.cx, ids!(chip)).area().rect(&w.cx).center()
    };
    assert!(row.area().rect(&w.cx).contains(at));
    at
}

#[test]
fn another_sketch_cannot_start_entry_during_an_ask() {
    let mut m = fixed(64);
    let mut doc = Document::from_json(&m.json).unwrap();
    let other = doc.add_sketch(solid_engine::Plane::Xy);
    doc.sketch_add(
        other,
        Outline::Rect {
            center: [0., 0.],
            size: [4., 4.],
        },
    )
    .unwrap();
    let parent = doc.extrude(other, 3.).unwrap();
    m.json = doc.to_json();
    let mut cells = 0;
    for sent in ["12", "44"] {
        for way in [
            Entry::Row,
            Entry::Name,
            Entry::SketchMenu,
            Entry::FeatureMenu,
        ] {
            let target = if way == Entry::FeatureMenu {
                parent
            } else {
                other
            };
            assert_eq!(way.target(&doc, target), Some(other));
            let run = |held| {
                let mut w = distance(&m);
                send(&mut w, Typed::Value, sent, held, false);
                if held {
                    assert!(!w.app.ui.view(&w.cx, ids!(feature_bar)).visible());
                    assert!(!w.app.ui.view(&w.cx, ids!(centre_slot)).visible());
                    let at = other_row(&w, target, way);
                    // Return can itself have a continuation. A refused
                    // press must add nothing to what was already there.
                    let before = w.app.deferred_input.backlog();
                    let (button, times): (_, &[f64]) = match way {
                        Entry::SketchMenu | Entry::FeatureMenu => (MouseButton::SECONDARY, &[100.]),
                        _ => (MouseButton::PRIMARY, &[100., 100.1]),
                    };
                    for time in times {
                        press::mouse_at(&mut w, at, button, *time, false);
                        assert!(w.app.waiting_for_ask());
                        assert!(w.app.s.entry.is_none());
                        assert!(w.app.open_menu_target(&w.cx).is_none());
                        assert_eq!(w.app.deferred_input.backlog(), before);
                        assert_eq!(w.bar(), WAIT);
                    }
                }
                let trial = finish(&mut w, false);
                assert_eq!(w.app.deferred_input.backlog(), 0);
                assert!(w.app.s.entry.is_none());
                assert_eq!(w.app.s.editor.as_ref().unwrap().id, m.sketch);
                trial
            };
            let faults = compare(run(false), run(true), Some(CLICK), kept(sent));
            assert!(faults.is_empty(), "{way:?} {sent}: {faults:?}");
            cells += 1;
        }
    }
    assert_eq!(cells, 8);
}

fn pending() -> Win {
    let mut w = Win::in_part(&Made {
        json: GUIDE.into(),
        sketch: GUIDE_SKETCH,
        ids: Default::default(),
        part: true,
    });
    w.app.pick(&mut w.cx, Some(w.sketch), false);
    w.draw();
    hit(&mut w, ids!(edit_sketch));
    assert!(
        w.app.s.entry.is_some() && w.app.s.editor.is_none(),
        "{}",
        w.bar()
    );
    assert!(w.bar().contains("Checking support edges"));
    w
}

#[test]
fn the_ask_filter_passes_every_window_input_during_entry() {
    let mut w = pending();
    let mut source = distance(&fixed(64));
    assert_eq!(Input::EVENTS.len(), 19);
    for &kind in Input::EVENTS {
        // Use the same events as the ask table, including releases and
        // intermediate text. Entry's own tables exercise downstream dispatch.
        source.recorded = Some(vec![]);
        kind.send(&mut source);
        let events = source.recorded.take().unwrap();
        assert!(!events.is_empty(), "{kind:?}");
        for event in events {
            assert!(w.app.s.entry.is_some() && w.app.s.editor.is_none());
            assert!(w.app.ask().is_none() && !w.app.waiting_for_ask());
            w.app.entry_press.observe(&event);
            assert!(
                matches!(w.app.filter_ask_input(&mut w.cx, &event), Ok(None)),
                "{kind:?}"
            );
        }
    }
    release_all(&mut w.app, &mut w.cx);
}

#[test]
fn cancellation_retires_before_reentry_and_an_ask_send() {
    let mut w = pending();
    w.key(KeyCode::Escape, false);
    assert!(w.app.s.entry.is_none() && w.app.s.editor.is_none());
    assert!(w.bar().contains("Edit Sketch cancelled"), "{}", w.bar());
    release_all(&mut w.app, &mut w.cx);
    w.draw();
    assert!(w.bar().contains("Edit Sketch cancelled"));
    hit(&mut w, ids!(edit_sketch));
    w.event(Event::Signal);
    assert!(w.app.entry_end.is_none());
    assert!(
        w.app.s.editor.is_some() && w.app.s.entry.is_none(),
        "{}",
        w.bar()
    );
    fill_to_worker(&mut w.app.s.doc, GUIDE_SKETCH);
    double_click_length_1(&mut w);
    w.draw();
    send(&mut w, Typed::Value, "16", true, false);
    assert!(w.app.waiting_for_ask() && w.app.s.entry.is_none());
    assert!(w.app.entry_end.is_none() && !w.bar().contains("Edit Sketch cancelled"));
    release(&mut w);
}
