//! Law U (fieldundo1, N-457): a field's Undo and Redo reach only what was typed in the present
//! visit of the present binding.
//!
//! Stage 1 measured that a field's own Undo, used after an exit, brought back the text the field
//! showed before the write (a rounded "360" for an angle of 359.9999996), and the next exit
//! wrote it as typed; and that text typed and erased in one visit came back in a later one, in
//! another row too. The table is generated from the lists that define the class: every field of
//! every kind of row (`shown_fields` of one item of every kind in the sessions' parts, every
//! field, not one), the Section's fields, a dimension's Value by both routes; by every exit
//! (`FieldExit`'s Return, Blur by Tab and by a click, Escape, and Save by the button and by
//! Cmd+S); by what follows (Undo once, Undo to the end, Undo then Redo, Redo alone); by every
//! next exit. Each cell asserts that the saved bytes are the bytes after the first exit. The
//! cross-visit cells come back by each way the focus arrives. Focus changes are given to the
//! window as the platform gives them, `Event::KeyFocus` through `App::handle_event`, so the door
//! sees them.
use super::*;
use crate::panel_text::Binding;

mod unheld;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Door {
    Return,
    Tab,
    Click,
    Escape,
    Save,
    CmdS,
    /// Save As's dialog answering with a path (`commit_reply_field`): the text is taken and the
    /// focus stays in the field. Not in `DOORS`: it is the first exit of its own table.
    SaveAsAnswer,
}
const DOORS: [Door; 6] = [Door::Return, Door::Tab, Door::Click, Door::Escape, Door::Save, Door::CmdS];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Then {
    UndoOnce,
    UndoToEnd,
    UndoRedo,
    RedoAlone,
}
const THENS: [Then; 4] = [Then::UndoOnce, Then::UndoToEnd, Then::UndoRedo, Then::RedoAlone];

/// The ways the focus comes back to a field (progress table (ii)).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// A press on the field, as the platform gives it.
    Click,
    /// Shift+Tab from the next field: the platform's traversal gives the focus as the user's.
    TabBack,
    /// `set_key_focus` in the app's code (`deferred_input.rs:556`, `feature_dimensions.rs:181`,
    /// `tree_menu.rs:421`).
    Code,
    /// The accessibility FOCUS action and the remote's `ui act focus` / `ui type`: the platform's
    /// fallback (`a11y.rs`) is `set_key_focus_from_user`.
    Accessibility,
}
const WAYS: [Way; 4] = [Way::Click, Way::TabBack, Way::Code, Way::Accessibility];

/// One field of one document, in a window of its own.
struct Visit {
    cx: Cx,
    app: App,
    place: TempPlace,
    json: String,
    key: LiveId,
    shown: String,
    widget: WidgetRef,
    input: TextInputRef,
    target: UiCheckTarget,
    select: Select,
}

#[derive(Clone, Copy)]
enum Select {
    Row(ItemId),
    Dimension(ItemId, u32),
    Section(usize),
    Pattern,
}

fn caption(app: &App, key: LiveId, field: Field) -> String {
    if let Some(i) = panel_text::ROWS.iter().position(|row| *row == key) {
        if let Some((caption, _)) = app.s.panel_text.meaning.rows.get(i) {
            return caption.clone();
        }
    }
    match field {
        Field::Name | Field::PartName => "Name".into(),
        Field::Position(i) => format!("Position {}", ["X", "Y", "Z"][i]),
        Field::Rotation(i) => format!("Rotation {}", ["X", "Y", "Z"][i]),
        Field::Density => "Density".into(),
        Field::Dimension(k) => format!("Dimension {k} Value"),
        _ => "field".into(),
    }
}

/// Every field of one item of every kind in the sessions' parts, and the dimension's Value by
/// both routes (the 64-circle sketch goes to the sketch worker).
fn every_field() -> Vec<(String, String, Select, Field)> {
    let mut out = vec![];
    let mut kinds = std::collections::HashSet::new();
    let shapes = shapes();
    // Stage 1's Angle document first: its pattern stands for the pattern kind.
    let angle = seed(Angle).json;
    for part in [angle.as_str(), BRACKET, TWOFAIL, FLANGE, SHAFT, ENCLOSURE, shapes.as_str()] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(part).unwrap();
        app.document_changed(&mut cx);
        for item in Document::from_json(part).unwrap().items() {
            let kind = match item.shape() {
                Some(shape) => format!("shape {:?}", std::mem::discriminant(shape)),
                None => format!("{:?}", std::mem::discriminant(&item.kind)),
            };
            if !kinds.insert(kind) {
                continue;
            }
            click(&mut app, &mut cx, item.id, false, false, 1);
            app.refresh_panels(&mut cx);
            for (key, field, _) in app.s.shown_fields.clone() {
                let what = format!("{} {}", item.name, caption(&app, key, field));
                out.push((what, part.to_string(), Select::Row(item.id), field));
            }
        }
    }
    for road in [Length, Diameter] {
        let s = seed(road);
        let Field::Dimension(dim) = s.field else { unreachable!() };
        let what = format!("{:?} (dimension Value, {})", road, if matches!(road, Diameter) { "sketch worker" } else { "on the window's thread" });
        out.push((what, s.json, Select::Dimension(s.id, dim), s.field));
    }
    out
}

const SECTION: [LiveId; 2] = [live_id!(section_plane), live_id!(section_offset)];

impl Visit {
    fn new(json: &str, select: Select, field: Option<Field>) -> Self {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(json).unwrap();
        app.document_changed(&mut cx);
        let key = match select {
            Select::Row(id) | Select::Dimension(id, _) => {
                click(&mut app, &mut cx, id, false, false, 1);
                if let Select::Dimension(_, dim) = select {
                    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
                    app.pick_label(&mut cx, dim.into(), false, None);
                }
                app.refresh_panels(&mut cx);
                let field = field.unwrap();
                app.s.shown_fields.iter().find(|(_, f, _)| *f == field).unwrap().0
            }
            Select::Section(i) => {
                app.toggle_section(&mut cx);
                SECTION[i]
            }
            Select::Pattern => unreachable!("Visit::pattern"),
        };
        let widget = app.ui.widget(&cx, &[key]);
        let input = app.ui.text_input(&cx, &[key]);
        let target = UiCheckTarget::new(&mut cx);
        let shown = input.text();
        Self { cx, app, place: TempPlace::new("law-u"), json: json.into(), key, shown, widget, input, target, select }
    }

    /// The document as it was, the field as shown, its focus given by a press (through the door).
    fn start(&mut self) {
        self.app.s.disk_version = None;
        self.app.s.open_document = None;
        let path = self.place.join("case.solid");
        if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
        self.app.s.path = Some(path);
        if !matches!(self.select, Select::Section(_)) {
            self.app.s.doc = Document::from_json(&self.json).unwrap();
            self.app.document_changed(&mut self.cx);
        }
        if matches!(self.select, Select::Pattern) {
            // The last cell's field may still hold the focus and a draft, which a refresh keeps:
            // the focus goes first, and the row's fields show the document as it was.
            self.cx.set_key_focus(Area::Empty);
            self.flush();
            self.app.s.doc = Document::from_json(&self.json).unwrap();
            self.app.document_changed(&mut self.cx);
            self.app.s.select_sketch(Some(crate::dimensions::Pick::Curve(1)), false);
            self.app.document_changed(&mut self.cx);
        }
        self.app.refresh_panels(&mut self.cx);
        // A fresh window's field: nothing typed in it yet.
        self.input.set_text(&mut self.cx, &self.input.text());
        self.shown = self.input.text();
        self.draw();
        self.give_focus(&self.widget.clone(), Way::Click);
        assert!(self.cx.has_key_focus(self.input.area()), "the field takes the focus");
    }

    fn draw(&mut self) {
        let widget = self.widget.clone();
        self.target.draw(&mut self.cx, &widget, dvec2(170., 32.));
    }

    /// An event through the window, then any focus change it asked for, as the platform delivers
    /// it: `Event::KeyFocus` through `App::handle_event`.
    fn send(&mut self, event: Event) {
        send(&mut self.app, &mut self.cx, event);
        self.flush();
        self.frame();
    }

    /// The frame the window asks for when a field waits for it to take the keys (N-633): the
    /// field drawn, then what the window does after a frame (`App::field_keys_frame`: the field
    /// takes the keys and the keys held for it are given back).
    fn frame(&mut self) {
        if self.app.field_keys_waiting() {
            self.draw();
            self.app.field_keys_frame(&mut self.cx);
            self.flush();
        }
    }

    fn flush(&mut self) {
        for _ in 0..4 {
            let prev = self.cx.keyboard.key_focus();
            self.cx.action(());
            self.cx.handle_actions();
            let focus = self.cx.keyboard.key_focus();
            if focus == prev {
                return;
            }
            send(&mut self.app, &mut self.cx, Event::KeyFocus(KeyFocusEvent { prev, focus }));
        }
    }

    fn give_focus(&mut self, target: &WidgetRef, way: Way) {
        let area = target.area();
        match way {
            Way::Click | Way::TabBack | Way::Accessibility => self.cx.set_key_focus_from_user(area),
            Way::Code => self.cx.set_key_focus(area),
        }
        self.flush();
    }

    fn come_back(&mut self, way: Way) {
        if self.cx.has_key_focus(self.input.area()) {
            return;
        }
        self.draw();
        match way {
            Way::Click => self.press_field(),
            _ => self.give_focus(&self.widget.clone(), way),
        }
        assert!(self.cx.has_key_focus(self.input.area()), "back in the field by {way:?}");
    }

    /// A press and release on the field, as the window delivers them.
    fn press_field(&mut self) {
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let abs = self.input.area().rect(&self.cx).center();
        let button = MouseButton::PRIMARY;
        self.send(Event::MouseDown(MouseDownEvent { abs, button, window_id, modifiers: Default::default(), handled: Default::default(), time: 1. }));
        self.send(Event::MouseUp(MouseUpEvent { abs, button, window_id, modifiers: Default::default(), time: 1.1 }));
        if !self.cx.has_key_focus(self.input.area()) {
            // The check target is not the window's own hit list: the press gives the focus as
            // the platform's TextInput does on a press.
            self.give_focus(&self.widget.clone(), Way::Click);
        }
    }

    fn settle(&mut self) {
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.input_is_held() {
            assert!(std::time::Instant::now() < until, "waiting for held input to clear");
            self.frame();
            self.send(Event::Signal);
            std::thread::yield_now();
        }
        crate::tests::wait_for_file(&mut self.cx, &mut self.app);
        // The platform's turn after the file's answer: a focus the answer asked for lands.
        self.flush();
    }

    fn away(&self) -> WidgetRef {
        let away = if self.key == live_id!(name) { ids!(pos_y) } else { ids!(name) };
        self.app.ui.widget(&self.cx, away)
    }

    fn leave(&mut self, door: Door) {
        match door {
            Door::Return => self.send(key(KeyCode::ReturnKey, Default::default())),
            Door::Escape => self.send(key(KeyCode::Escape, Default::default())),
            Door::Tab => {
                self.send(key(KeyCode::Tab, Default::default()));
                if self.cx.has_key_focus(self.input.area()) {
                    let away = self.away();
                    self.give_focus(&away, Way::TabBack);
                }
            }
            Door::Click => {
                let away = self.away();
                self.give_focus(&away, Way::Click);
            }
            Door::Save => {
                assert!(self.app.command(&mut self.cx, Command::Save));
                self.flush();
            }
            Door::CmdS => self.send(key(KeyCode::KeyS, primary(false))),
            Door::SaveAsAnswer => {
                self.app.s.asked = Some(crate::state::Asked::Save);
                let path = self.app.s.path.clone().unwrap();
                self.app.handle_actions(&mut self.cx, &[Box::new(FileDialogAction::SaveFileSelected { id: live_id!(dialog), path })]);
                self.flush();
            }
        }
        self.settle();
    }

    fn undo(&mut self) {
        self.send(key(KeyCode::KeyZ, primary(false)));
    }

    fn redo(&mut self) {
        self.send(key(KeyCode::KeyZ, primary(true)));
    }

    fn then(&mut self, then: Then) -> Vec<String> {
        let mut seen = vec![];
        match then {
            Then::UndoOnce => {
                self.undo();
                seen.push(self.input.text());
            }
            Then::UndoToEnd => {
                for _ in 0..12 {
                    self.undo();
                    let t = self.input.text();
                    let end = seen.last() == Some(&t);
                    seen.push(t);
                    if end {
                        break;
                    }
                }
            }
            Then::UndoRedo => {
                self.undo();
                seen.push(self.input.text());
                self.redo();
                seen.push(self.input.text());
            }
            Then::RedoAlone => {
                self.redo();
                seen.push(self.input.text());
            }
        }
        seen
    }

    /// What the window holds: the saved file, and for the Section (a view, not in the file) its
    /// fields' values.
    fn saved(&mut self) -> String {
        if !matches!(self.select, Select::Section(_)) || self.app.s.path.as_ref().is_some_and(|p| !p.exists()) {
            assert!(self.app.command(&mut self.cx, Command::Save));
            self.flush();
            self.settle();
        }
        let mut bytes = std::fs::read_to_string(self.app.s.path.as_ref().unwrap()).unwrap();
        if matches!(self.select, Select::Section(_)) {
            bytes += &format!("\nsection {:?}", self.app.s.view_section());
        }
        bytes
    }

    /// The edit of the first visit: the last character taken off.
    fn edit(&mut self) {
        self.send(key(KeyCode::KeyA, primary(false)));
        self.send(key(KeyCode::ArrowRight, Default::default()));
        self.send(key(KeyCode::Backspace, Default::default()));
    }

    /// One cell: edit, leave by `first`, the file then; back, `then`, leave by `next`; the file
    /// must be the same. None when it is.
    fn cell(&mut self, first: Door, then: Then, next: Door) -> Option<String> {
        self.start();
        self.edit();
        let typed = self.input.text();
        self.leave(first);
        let given = self.input.text();
        let after_first = self.saved();
        self.come_back(Way::Click);
        let seen = self.then(then);
        let shown = self.input.text();
        if matches!(next, Door::Save | Door::CmdS) || self.cx.has_key_focus(self.input.area()) {
            self.leave(next);
        }
        let after_next = self.saved();
        (after_next != after_first).then(|| {
            format!("typed {typed:?} given {given:?} then {seen:?} shown {shown:?}: the next exit wrote")
        })
    }

    /// A cross-visit cell: "1" typed at the end and erased (nothing written), the focus taken
    /// away with no key, back by `way`, `then`, Return.
    fn cross(&mut self, way: Way, then: Then) -> Option<String> {
        self.start();
        let before = self.saved();
        self.come_back(Way::Click);
        let n = self.input.text().len();
        self.select(n);
        self.send(text("1"));
        self.send(key(KeyCode::Backspace, Default::default()));
        assert_eq!(self.input.text(), self.shown);
        let away = self.away();
        self.give_focus(&away, Way::Click);
        self.settle();
        self.come_back(way);
        let seen = self.then(then);
        self.leave(Door::Return);
        let after = self.saved();
        (after != before).then(|| format!("back by {way:?}, then {seen:?}: wrote"))
    }

    fn select(&mut self, at: usize) {
        use a11y_tree::{ActionArg, ActionRequest, ActionResult, Actions, NodeId};
        let request = ActionRequest { req: 0, node: NodeId::widget(self.input.widget_uid().0), action: Actions::SET_TEXT_SELECTION, arg: ActionArg::Range(at as u32, at as u32) };
        let mut field = self.input.borrow_mut().unwrap();
        assert_eq!(field.handle_action(&mut self.cx, &request, &mut Scope::empty()), ActionResult::Handled);
    }
}

fn table(first: Door) {
    let (mut cells, mut faults) = (0, vec![]);
    for (what, json, select, field) in every_field() {
        let mut v = Visit::new(&json, select, Some(field));
        for then in THENS {
            for next in DOORS {
                cells += 1;
                if let Some(fault) = v.cell(first, then, next) {
                    faults.push(format!("{what} ({:?}): {first:?} {then:?} {next:?}: {fault}", v.shown));
                }
            }
        }
    }
    for f in faults.iter().take(12) {
        eprintln!("LAW-U {f}");
    }
    eprintln!("LAW-U table first={first:?}: {cells} cells, {} write after the field's Undo", faults.len());
    assert!(faults.is_empty(), "law U: {} of {cells} cells wrote what the next visit did not type", faults.len());
}

#[test]
fn law_u_after_return() { table(Door::Return); }
#[test]
fn law_u_after_tab() { table(Door::Tab); }
#[test]
fn law_u_after_a_click() { table(Door::Click); }
#[test]
fn law_u_after_escape() { table(Door::Escape); }
#[test]
fn law_u_after_save() { table(Door::Save); }
#[test]
fn law_u_after_cmd_s() { table(Door::CmdS); }

/// The Section's two fields (a view setting: its values are read with the file).
#[test]
fn law_u_section() {
    let (mut cells, mut faults) = (0, vec![]);
    let json = seed(X).json;
    for i in 0..2 {
        let mut v = Visit::new(&json, Select::Section(i), None);
        for first in DOORS {
            for then in THENS {
                for next in DOORS {
                    cells += 1;
                    if let Some(fault) = v.cell(first, then, next) {
                        faults.push(format!("section {i} ({:?}): {first:?} {then:?} {next:?}: {fault}", v.shown));
                    }
                }
            }
        }
    }
    for f in faults.iter().take(8) {
        eprintln!("LAW-U {f}");
    }
    eprintln!("LAW-U section: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

/// The cross-visit cells, by every way the focus arrives (a visit that ends by the focus leaving
/// and coming back with no key between, the trap of the brief's section 2).
#[test]
fn law_u_across_visits() {
    let (mut cells, mut faults) = (0, vec![]);
    let mut kinds: Vec<(String, String, Select, Field)> = every_field().into_iter()
        .filter(|(what, ..)| what.starts_with("Circular Pattern") || what.starts_with("Box 1") || what.contains("dimension Value"))
        .collect();
    kinds.dedup_by(|a, b| a.0 == b.0);
    for (what, json, select, field) in kinds {
        let mut v = Visit::new(&json, select, Some(field));
        for way in WAYS {
            for then in THENS {
                cells += 1;
                if let Some(fault) = v.cross(way, then) {
                    faults.push(format!("{what} ({:?}): {fault}", v.shown));
                }
            }
        }
    }
    for f in faults.iter().take(12) {
        eprintln!("LAW-U {f}");
    }
    eprintln!("LAW-U across visits: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

fn two_boxes() -> String {
    let mut doc = Document::from_json(include_str!("../../../../../finish/reach_parts/box.solid")).unwrap();
    doc.set_position(1, [2.123456789, 3.987654321, 0.]);
    let id = doc.add(solid_model::ShapeKind::Box);
    doc.set_position(id, [2.123456711, 93.987654321, 0.]);
    doc.save_snapshot().into_document().to_json()
}

/// The cross-row cells: X of Box 1 typed and erased, then Box 2 (both show 2.123457). By
/// leaving first (law (a)), and with the focus staying in the field while the row changes, as an
/// accessibility press on the row gives it (progress table (i)): law (c).
#[test]
fn law_u_across_rows() {
    let mut faults = vec![];
    let mut cells = 0;
    for leaves in [true, false] {
        for then in THENS {
            cells += 1;
            let json = two_boxes();
            let mut v = Visit::new(&json, Select::Row(1), Some(Field::Position(0)));
            v.start();
            let before = v.saved();
            v.come_back(Way::Click);
            let n = v.input.text().len();
            v.select(n);
            v.send(text("1"));
            v.send(key(KeyCode::Backspace, Default::default()));
            if leaves {
                v.give_focus(&v.app.ui.widget(&v.cx, ids!(viewport)), Way::Click);
            }
            click(&mut v.app, &mut v.cx, 2, false, false, 1);
            v.flush();
            v.app.refresh_panels(&mut v.cx);
            assert_eq!(v.input.text(), "2.123457");
            assert_eq!(v.cx.has_key_focus(v.input.area()), !leaves, "the focus stays only when it was not taken away");
            v.come_back(Way::Click);
            let seen = v.then(then);
            v.leave(Door::Return);
            let after = v.saved();
            if after != before {
                faults.push(format!("leaves={leaves} {then:?}: seen {seen:?}: wrote {:?}", Document::from_json(&after).unwrap().items().iter().map(|i| i.position[0]).collect::<Vec<_>>()));
            }
        }
    }
    for f in &faults {
        eprintln!("LAW-U row {f}");
    }
    eprintln!("LAW-U across rows: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

/// Law (c) under the focus by a meaning: Extrude 1's Depth typed and erased, then Both sides
/// toggled as an accessibility press gives it (the focus stays), Cmd+Z, Return.
#[test]
fn law_u_meaning_changes_under_the_focus() {
    let mut faults = vec![];
    let mut cells = 0;
    let fields = every_field();
    let Some((what, json, select, field)) = fields.into_iter().find(|(what, _, _, f)| what.starts_with("Extrude") && *f == Field::Size(0)) else { panic!("an Extrude depth") };
    for then in THENS {
        cells += 1;
        let mut v = Visit::new(&json, select, Some(field));
        v.start();
        let before = v.saved();
        v.come_back(Way::Click);
        let n = v.input.text().len();
        v.select(n);
        v.send(text("1"));
        v.send(key(KeyCode::Backspace, Default::default()));
        let binding = v.app.s.panel_text.property(match select { Select::Row(id) => id, _ => unreachable!() }, v.key, field);
        let toggle = v.app.ui.check_box(&v.cx, ids!(both_sides));
        let uid = toggle.widget_uid();
        let active = toggle.active(&v.cx);
        let actions = v.cx.capture_actions(|cx| cx.widget_action(uid, CheckBoxAction::Change(!active)));
        toggle.set_active(&mut v.cx, !active, Animate::No);
        v.app.handle_actions(&mut v.cx, &actions);
        v.flush();
        v.settle();
        v.app.refresh_panels(&mut v.cx);
        let rebound = v.app.s.panel_text.property(match select { Select::Row(id) => id, _ => unreachable!() }, v.key, field) != binding;
        assert!(v.cx.has_key_focus(v.input.area()), "the focus stays in the field");
        // The file with the toggle and nothing else (the bytes a Save writes, stage 1).
        let toggled = v.app.s.doc.save_snapshot().into_document().to_json();
        let seen = v.then(then);
        let shown = v.input.text();
        v.leave(Door::Return);
        let after = v.saved();
        if after != toggled {
            faults.push(format!("{what}: rebound={rebound} {then:?} seen {seen:?} shown {shown:?}: the Return wrote"));
        }
        let _ = before;
    }
    for f in &faults {
        eprintln!("LAW-U meaning {f}");
    }
    eprintln!("LAW-U meaning under the focus: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

/// Measured before the change (progress table of the controls): where the caret and the
/// selection are after arriving by a press and by Tab, and what Cmd+Z does in a visited field.
#[test]
fn law_u_arrival_print() {
    let json = two_boxes();
    let mut v = Visit::new(&json, Select::Row(1), Some(Field::Position(0)));
    v.start();
    let at_click = TextInputRef::selection(&v.input);
    v.leave(Door::Tab);
    v.give_focus(&v.widget.clone(), Way::TabBack);
    let at_tab = TextInputRef::selection(&v.input);
    eprintln!("LAW-U ARRIVAL click {:?}..{:?} tab {:?}..{:?}", at_click.anchor.index, at_click.cursor.index, at_tab.anchor.index, at_tab.cursor.index);
    let _ = Binding::Section;
}

/// The circular pattern's angle in a saved file (stage 1's Angle document: item 2).
fn angle_of(bytes: &str) -> Option<f64> {
    match &Document::from_json(bytes).unwrap().item(2)?.kind {
        solid_model::Kind::Pattern { pattern: PatternKind::Circular { angle, .. }, .. } => Some(*angle),
        _ => None,
    }
}

/// A sketch with a Sketch Row of a circle (count 23, spacing 8.25 along X), in Edit Sketch with
/// the row's first circle picked: its fields are bound to the pattern (`Binding::SketchPattern`).
fn sketch_row() -> String {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(solid_engine::Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [15., 10.], radius: 2. }).unwrap();
    app.s.editor.as_mut().unwrap().picked = vec![crate::dimensions::Pick::Curve(1)];
    app.document_changed(&mut cx);
    let press = |app: &mut App, cx: &mut Cx, path: &[LiveId]| {
        let uid = app.ui.button(cx, path).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
        app.handle_actions(cx, &actions);
    };
    press(&mut app, &mut cx, ids!(sketch_row));
    for (path, value) in [(ids!(copy_count), "23"), (ids!(copy_spacing), "8.25"), (ids!(copy_direction), "X")] {
        let field = app.ui.text_input(&cx, path);
        field.set_text(&mut cx, value);
        let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(), TextInputAction::Returned(value.into(), Default::default())));
        app.handle_actions(&mut cx, &actions);
    }
    assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), 23, "the row is made");
    app.s.doc.save_snapshot().into_document().to_json()
}

impl Visit {
    /// The sketch row's field `key`, in Edit Sketch with the row's first circle picked.
    fn pattern(json: &str, key: LiveId) -> Self {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(json).unwrap();
        app.document_changed(&mut cx);
        let sketch = app.s.doc.items().iter().find(|i| crate::features::sketch(&app.s.doc, i.id).is_some()).unwrap().id;
        click(&mut app, &mut cx, sketch, false, false, 1);
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
        app.s.select_sketch(Some(crate::dimensions::Pick::Curve(1)), false);
        app.document_changed(&mut cx);
        app.refresh_panels(&mut cx);
        let widget = app.ui.widget(&cx, &[key]);
        let input = app.ui.text_input(&cx, &[key]);
        let target = UiCheckTarget::new(&mut cx);
        let shown = input.text();
        Self { cx, app, place: TempPlace::new("law-u"), json: json.into(), key, shown, widget, input, target, select: Select::Pattern }
    }
}

/// The sketch row's Count and Spacing (bound while a row is edited). Their text is taken by the
/// row's Apply and by Return in Spacing (Return in Count goes on to Spacing; Tab, a click, Escape
/// and Save take neither): those are the first exits. Then what follows, then every next exit,
/// and Apply last, which takes whatever the fields show: the file must be the file after the
/// first exit ("The sketch pattern already has these settings").
#[test]
fn law_u_sketch_pattern() {
    let (mut cells, mut faults) = (0, vec![]);
    let json = sketch_row();
    for key in [live_id!(copy_count), live_id!(copy_spacing)] {
        let firsts: &[PatternTake] = if key == live_id!(copy_spacing) { &[PatternTake::Apply, PatternTake::Return] } else { &[PatternTake::Apply] };
        for &first in firsts {
            for then in THENS {
                for next in DOORS {
                    cells += 1;
                    // A window of its own for each cell: Edit Sketch keeps the row as applied.
                    let mut v = Visit::pattern(&json, key);
                    v.start();
                    v.edit();
                    let typed = v.input.text();
                    v.take_pattern(first);
                    let after_first = v.saved();
                    v.come_back(Way::Click);
                    let seen = v.then(then);
                    if matches!(next, Door::Save | Door::CmdS) || v.cx.has_key_focus(v.input.area()) {
                        v.leave(next);
                    }
                    v.take_pattern(PatternTake::Apply);
                    let after = v.saved();
                    if after != after_first {
                        faults.push(format!("{key} ({:?}): {first:?} {then:?} {next:?} then Apply: typed {typed:?} then {seen:?}: wrote", v.shown));
                    }
                }
            }
        }
    }
    for f in faults.iter().take(8) {
        eprintln!("LAW-U {f}");
    }
    eprintln!("LAW-U sketch pattern: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

#[derive(Debug, Clone, Copy)]
enum PatternTake {
    /// The row's Apply button, the field's blur in the same batch (as a press elsewhere).
    Apply,
    /// Return in Spacing.
    Return,
}

impl Visit {
    fn take_pattern(&mut self, take: PatternTake) {
        match take {
            PatternTake::Return => self.send(key(KeyCode::ReturnKey, Default::default())),
            PatternTake::Apply => {
                let uid = self.app.ui.button(&self.cx, ids!(copy_apply)).widget_uid();
                let field = self.input.widget_uid();
                let focused = self.cx.has_key_focus(self.input.area());
                let actions = self.cx.capture_actions(|cx| {
                    if focused { cx.widget_action(field, TextInputAction::KeyFocusLost); }
                    cx.widget_action(uid, ButtonAction::Clicked(Default::default()));
                });
                self.app.handle_actions(&mut self.cx, &actions);
                self.flush();
            }
        }
        self.settle();
    }
}

/// Controls, which pass before and after the change. (d) inside one visit "1" then Cmd+Z writes
/// nothing, and "11", Cmd+Z, Cmd+Shift+Z writes 11; (f) a field only visited is not written and
/// the visit's opening sends no `Changed`; the accessibility SET_VALUE and REPLACE_TEXT (as the
/// remote's `ui type`, after its FOCUS) are written as before; the caret and the selection after
/// arriving by a press and by Tab are what they were.
#[test]
fn law_u_controls() {
    let mut v = Visit::new(&seed(Angle).json, Select::Row(2), Some(Field::Size(4)));
    assert_eq!(v.shown, "360");
    let angle = |bytes: &str| angle_of(bytes);
    let mut wrong = vec![];
    // (d)
    for (what, keys, want) in [("1 then Cmd+Z", &["1", "undo"][..], Some(359.9999996)), ("11, Cmd+Z, Cmd+Shift+Z", &["all", "11", "undo", "redo"][..], Some(11.))] {
        for next in [Door::Return, Door::Tab, Door::Click, Door::Save, Door::CmdS] {
            v.start();
            for k in keys {
                match *k {
                    "undo" => v.undo(),
                    "redo" => v.redo(),
                    "all" => v.send(key(KeyCode::KeyA, primary(false))),
                    t => v.send(text(t)),
                }
            }
            v.leave(next);
            let got = angle(&v.saved());
            if got != want { wrong.push(format!("(d) {what} {next:?}: {got:?} for {want:?}")); }
        }
    }
    // (f) visited only, by each way; the opening sends no Changed.
    for way in WAYS {
        for next in [Door::Return, Door::Tab, Door::Click, Door::Save, Door::CmdS, Door::Escape] {
            v.start();
            let before = v.saved();
            let away = v.away();
            v.give_focus(&away, Way::Click);
            v.draw();
            let area = v.input.area();
            match way {
                Way::Code => v.cx.set_key_focus(area),
                _ => v.cx.set_key_focus_from_user(area),
            }
            let prev = v.cx.keyboard.key_focus();
            v.cx.action(());
            v.cx.handle_actions();
            let focus = v.cx.keyboard.key_focus();
            let actions = v.cx.capture_actions(|cx| v.app.handle_event(cx, &Event::KeyFocus(KeyFocusEvent { prev, focus })));
            let changed = v.input.changed(&actions).is_some();
            v.app.handle_actions(&mut v.cx, &actions);
            v.undo();
            v.leave(next);
            let after = v.saved();
            if changed || after != before { wrong.push(format!("(f) {way:?} {next:?}: Changed={changed} file same={}", after == before)); }
        }
    }
    // The Angle document as it stays (f): the pattern's third copy lands 0.0000004 degrees short
    // of the first, so two boxes of 60 x 10 x 40 stand apart: 48000 mm³ by hand (360 would make
    // three, 72000; 11 makes three that overlap, 35854.874, which is not said by hand here).
    let file = Document::from_json(&v.saved()).unwrap();
    let mesh = MeshEngine::new().build(&file.tagged_solid_of(2).unwrap()).unwrap();
    if !mesh.exact || (mesh.volume - 2. * 60. * 10. * 40.).abs() > 0.01 { wrong.push(format!("(f) the Angle part built {} mm3 for 48000", mesh.volume)); }
    // The accessibility edits, as the remote types: FOCUS, then the edit, then Return.
    for (whole, want) in [(true, 11.), (false, 11.)] {
        v.start();
        let away = v.away();
        v.give_focus(&away, Way::Click);
        v.draw();
        v.give_focus(&v.widget.clone(), Way::Accessibility);
        use a11y_tree::{ActionArg, ActionRequest, Actions, NodeId};
        let (action, arg) = if whole { (Actions::SET_VALUE, ActionArg::Text("11".into())) } else { (Actions::REPLACE_TEXT, ActionArg::Replace(0, 3, "11".into())) };
        v.send(Event::A11yAction(ActionRequest { req: 0, node: NodeId::widget(v.input.widget_uid().0), action, arg }));
        assert_eq!(v.input.text(), "11");
        v.leave(Door::Return);
        let got = angle(&v.saved());
        if got != Some(want) { wrong.push(format!("accessibility whole={whole}: {got:?}")); }
    }
    // The caret and the selection after arriving by a press and by Tab: as left (2..3 of "360").
    for way in [Way::Click, Way::TabBack] {
        v.start();
        v.select(2);
        v.send(key(KeyCode::ArrowLeft, KeyModifiers { shift: true, ..Default::default() }));
        let left = TextInputRef::selection(&v.input);
        let away = v.away();
        v.give_focus(&away, Way::Click);
        v.draw();
        v.give_focus(&v.widget.clone(), way);
        let now = TextInputRef::selection(&v.input);
        eprintln!("LAW-U ARRIVAL {way:?}: left {}..{} now {}..{}", left.anchor.index, left.cursor.index, now.anchor.index, now.cursor.index);
        if (now.anchor.index, now.cursor.index) != (2, 1) { wrong.push(format!("arrival {way:?}: {}..{}", now.anchor.index, now.cursor.index)); }
    }
    for w in &wrong { eprintln!("LAW-U control {w}"); }
    assert!(wrong.is_empty());
}

/// A composition still open at Save: what is written (measured on the branch before the change
/// and after; the brief's stop if it differs). "1" typed over 360, then "2" composing after it.
#[test]
fn law_u_composition_at_save() {
    let mut v = Visit::new(&seed(Angle).json, Select::Row(2), Some(Field::Size(4)));
    let mut seen = vec![];
    for door in [Door::Save, Door::CmdS] {
        v.start();
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text("1"));
        v.send(Event::TextInput(TextInputEvent { input: "2".into(), replace_last: true, ..Default::default() }));
        assert!(v.input.is_composing(), "the composition is open");
        let held = v.input.text();
        v.leave(door);
        let saved = v.saved();
        let angle = angle_of(&saved);
        eprintln!("LAW-U COMPOSITION {door:?}: field {held:?} composing; the file says {angle:?}; after: field {:?} composing={}", v.input.text(), v.input.is_composing());
        seen.push(angle);
    }
    eprintln!("LAW-U COMPOSITION written {seen:?}");
    // Measured before law U: the composed text is written (12) and the field keeps "12".
    assert_eq!(seen, [Some(12.), Some(12.)]);
}

/// What was built against a hand figure: Box 1 (60 x 10 x 40) with its Width typed 6.5 is
/// 6.5 x 10 x 40 = 2600 mm³ after the first exit, and stays 2600 mm³ whatever follows in the
/// field (Undo once, to the end, Undo then Redo, Redo alone) and whichever exit takes the field
/// next. Before law U the field's Undo brought back "60" and the next exit built 24000 mm³.
#[test]
fn law_u_box_volume_by_hand() {
    let json = include_str!("../../../../../finish/reach_parts/box.solid");
    let mut v = Visit::new(json, Select::Row(1), Some(Field::Size(0)));
    assert_eq!(v.shown, "60");
    let mut volumes = std::collections::HashMap::<String, f64>::new();
    let mut volume = |bytes: &str| *volumes.entry(bytes.into()).or_insert_with(|| {
        let file = Document::from_json(bytes).unwrap();
        let mesh = MeshEngine::new().build(&file.tagged_solid_of(1).unwrap()).unwrap();
        assert!(mesh.exact);
        mesh.volume
    });
    let hand = 6.5 * 10. * 40.;
    let (mut cells, mut faults) = (0, vec![]);
    for first in [Door::Return, Door::Tab, Door::Click, Door::Save, Door::CmdS] {
        for then in THENS {
            for next in DOORS {
                cells += 1;
                v.start();
                v.send(key(KeyCode::KeyA, primary(false)));
                v.send(text("6.5"));
                v.leave(first);
                let after_first = v.saved();
                let built_first = volume(&after_first);
                v.come_back(Way::Click);
                let seen = v.then(then);
                if matches!(next, Door::Save | Door::CmdS) || v.cx.has_key_focus(v.input.area()) {
                    v.leave(next);
                }
                let after_next = v.saved();
                let built = volume(&after_next);
                if (built_first - hand).abs() > 1e-6 || (built - hand).abs() > 1e-6 || after_next != after_first {
                    faults.push(format!("{first:?} {then:?} {next:?}: seen {seen:?}: built {built_first} then {built} mm3 for {hand}"));
                }
            }
        }
    }
    for f in faults.iter().take(8) {
        eprintln!("LAW-U box {f}");
    }
    eprintln!("LAW-U box by hand: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

/// An exit that takes the field's text while the focus stays in it: Save As's answer (Save and
/// Cmd+S give the focus to the view, `save_hand.rs`; Return, Tab and a click take it away). The
/// door sees no new visit, so the exit's own break is what empties the history. Box 1's Width
/// typed 6.5: 2600 mm³ by hand after the first exit and after the next, whatever follows.
#[test]
fn law_u_an_exit_with_the_focus_staying() {
    let json = include_str!("../../../../../finish/reach_parts/box.solid");
    let mut v = Visit::new(json, Select::Row(1), Some(Field::Size(0)));
    let mut volumes = std::collections::HashMap::<String, f64>::new();
    let mut volume = |bytes: &str| *volumes.entry(bytes.into()).or_insert_with(|| {
        let file = Document::from_json(bytes).unwrap();
        let mesh = MeshEngine::new().build(&file.tagged_solid_of(1).unwrap()).unwrap();
        assert!(mesh.exact);
        mesh.volume
    });
    let hand = 6.5 * 10. * 40.;
    let (mut cells, mut faults) = (0, vec![]);
    // Position X (a field that means itself, `Meaning::of`): no new binding at the refresh
    // empties its history, only the exit's own break. 2.5 typed over 0.0000009.
    let mut x = Visit::new(&seed(X).json, Select::Row(1), Some(Field::Position(0)));
    for then in THENS {
        for next in DOORS {
            cells += 1;
            x.start();
            x.send(key(KeyCode::KeyA, primary(false)));
            x.send(text("2.5"));
            x.leave(Door::SaveAsAnswer);
            x.settle();
            let stays = x.cx.has_key_focus(x.input.area()) && x.cx.key_focus_takes_text();
            // The file Save As wrote (a Save here would give the focus to the view).
            let after_first = std::fs::read_to_string(x.app.s.path.as_ref().unwrap()).unwrap();
            let seen = x.then(then);
            if matches!(next, Door::Save | Door::CmdS) || x.cx.has_key_focus(x.input.area()) {
                x.leave(next);
            }
            let after_next = x.saved();
            let at = Document::from_json(&after_next).unwrap().item(1).unwrap().position[0];
            if !stays || after_next != after_first || at != 2.5 {
                faults.push(format!("Save As, Position X {then:?} {next:?}: focus stayed {stays}, seen {seen:?}: X {at} for 2.5"));
            }
        }
    }
    for then in THENS {
        for next in DOORS {
            cells += 1;
            v.start();
            v.send(key(KeyCode::KeyA, primary(false)));
            v.send(text("6.5"));
            v.leave(Door::SaveAsAnswer);
            v.settle();
            let stays = v.cx.has_key_focus(v.input.area()) && v.cx.key_focus_takes_text();
            let after_first = std::fs::read_to_string(v.app.s.path.as_ref().unwrap()).unwrap();
            let built_first = volume(&after_first);
            let seen = v.then(then);
            if matches!(next, Door::Save | Door::CmdS) || v.cx.has_key_focus(v.input.area()) {
                v.leave(next);
            }
            let after_next = v.saved();
            let built = volume(&after_next);
            if !stays || (built_first - hand).abs() > 1e-6 || (built - hand).abs() > 1e-6 || after_next != after_first {
                faults.push(format!("Save As {then:?} {next:?}: focus stayed {stays}, seen {seen:?}: built {built_first} then {built} mm3 for {hand}"));
            }
        }
    }
    for f in faults.iter().take(8) {
        eprintln!("LAW-U {f}");
    }
    eprintln!("LAW-U focus staying: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}
