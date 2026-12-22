//! N-428. The operation and the field's original text decide whether Save
//! should see an edit. The expectations never inspect the app's edit flag.
use super::*;

mod handover;
mod visits;
use crate::refresh::tests::bar_answers::click;
use makepad_widgets::makepad_platform::event::keyboard::{CharOffset, FullTextState};
use solid_engine::{Engine, MeshEngine};
use solid_model::{Axis, PatternKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Type,
    Paste,
    EmptyPaste,
    Cut,
    Back,
    Delete,
    Undo,
    Redo,
    Preview,
    Commit,
    Cancel,
    Replace,
    External,
    Sync,
    Set,
    Remote,
    EmptyRemote,
}
use Op::*;

fn operations() -> Vec<(Op, KeyModifiers)> {
    let mut cases = vec![];
    for op in [
        Type,
        Paste,
        EmptyPaste,
        Cut,
        Undo,
        Redo,
        Preview,
        Commit,
        Cancel,
        Replace,
        External,
        Sync,
        Set,
        Remote,
        EmptyRemote,
    ] {
        cases.push((op, KeyModifiers::default()));
    }
    // Character, word and line. Include Control (word on non-Apple
    // platforms), as well as the Shift variants of each.
    for op in [Back, Delete] {
        for shift in [false, true] {
            for mode in 0..4 {
                cases.push((
                    op,
                    KeyModifiers {
                        shift,
                        alt: mode == 1,
                        logo: mode == 2,
                        control: mode == 3,
                        ..Default::default()
                    },
                ));
            }
        }
    }
    cases
}

#[test]
fn text_input_operations_stay_in_the_table() {
    // Follow the workspace's Makepad path, including in a rule-out copy.
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let toml = std::fs::read_to_string(manifest.join("Cargo.toml")).unwrap();
    let widgets = toml
        .lines()
        .find(|s| s.starts_with("makepad-widgets ="))
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap();
    let src =
        std::fs::read_to_string(manifest.join(widgets).join("core/src/text_input.rs")).unwrap();
    // The two Enter branches insert newlines only in multiline controls.
    let changes: Vec<_> = src.split("self.emit_change(cx, uid);").collect();
    let routes: &[(&str, &[Op])] = &[
        ("replace_range(", &[Remote, EmptyRemote, Set]),
        ("KeyCode::ReturnKey", &[]),
        ("KeyCode::ReturnKey", &[]),
        ("KeyCode::Backspace", &[Back]),
        ("KeyCode::Delete", &[Delete]),
        ("self.undo(cx)", &[Undo]),
        ("self.redo(cx)", &[Redo]),
        ("full_state_sync", &[Sync]),
        ("event.replace_range", &[Replace]),
        ("event.replace_last", &[Cancel]),
        (
            "event.was_paste",
            &[Type, Paste, EmptyPaste, Preview, Commit],
        ),
        ("Hit::TextRangeReplace", &[External]),
        ("Hit::TextCut", &[Cut]),
    ];
    assert_eq!(
        changes.len() - 1,
        routes.len(),
        "review the new TextInput operation and its saved file"
    );
    for (part, (route, ops)) in changes.iter().zip(routes) {
        assert!(part.contains(route), "{route}");
        for op in *ops {
            assert!(
                operations().iter().any(|(case, _)| case == op),
                "{route} lacks {op:?}"
            );
        }
    }
    for (op, _) in operations() {
        assert!(routes.iter().any(|(_, ops)| ops.contains(&op)), "{op:?}");
    }
    for route in [
        "A::SET_VALUE",
        "A::REPLACE_TEXT",
        "is_word_modifier(modifiers)",
        "is_line_delete_modifier(modifiers)",
    ] {
        assert!(src.contains(route), "{route}");
    }
    assert_eq!(operations().len(), 31);
}

/// The event, then the platform's turn after it, as the window gives it: the focus the handler
/// asked for lands (`Event::KeyFocus`), and the window's own actions come back, its `ResumeInput`
/// among them, until nothing moves. A worker's refusal gives the refused field the keys (N-656
/// law D, round 3), and the input held behind the worker waits for that focus to land.
fn send(app: &mut App, cx: &mut Cx, event: Event) {
    let mut actions = cx.capture_actions(|cx| app.handle_event(cx, &event));
    for _ in 0..100 {
        if !actions.is_empty() {
            let batch = std::mem::take(&mut actions);
            actions = cx.capture_actions(|cx| app.handle_actions(cx, &batch));
        }
        let prev = cx.keyboard.key_focus();
        cx.action(());
        cx.handle_actions();
        let focus = cx.keyboard.key_focus();
        if focus != prev {
            let moved = Event::KeyFocus(KeyFocusEvent { prev, focus });
            actions.extend(cx.capture_actions(|cx| app.handle_event(cx, &moved)));
        }
        if actions.is_empty() && focus == prev { break; }
    }
}
fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::KeyDown(KeyEvent {
        key_code: code,
        modifiers,
        ..Default::default()
    })
}
fn primary(shift: bool) -> KeyModifiers {
    KeyModifiers {
        logo: cfg!(target_os = "macos"),
        control: !cfg!(target_os = "macos"),
        shift,
        ..Default::default()
    }
}
fn text(value: &str) -> Event {
    Event::TextInput(TextInputEvent {
        input: value.into(),
        ..Default::default()
    })
}

#[derive(Debug, Clone, Copy)]
enum Road {
    Angle,
    X,
    Length,
    Diameter,
    Row,
}
use Road::*;
struct Seed {
    json: String,
    id: ItemId,
    field: Field,
    road: Road,
    shown: String,
}

fn seed(road: Road) -> Seed {
    let mut doc = Document::new();
    let (id, field, shown) = match road {
        Angle | X => {
            doc = Document::from_json(include_str!("../../../../finish/reach_parts/box.solid"))
                .unwrap();
            if matches!(road, X) {
                doc.set_position(1, [9e-7, 0., 0.]);
                (1, Field::Position(0), "0")
            } else {
                doc.set_position(1, [100., 0., 0.]);
                let id = doc
                    .pattern(
                        1,
                        PatternKind::Circular {
                            axis: Axis::Y,
                            center: [0.; 3],
                            angle: 359.9999996,
                            count: 3,
                        },
                    )
                    .unwrap();
                (id, Field::Size(4), "360")
            }
        }
        Diameter => {
            doc = crate::dimension_edit::circle_sketch(64);
            doc.sketch_set_dimension(1, 1, 2.123456789).unwrap();
            (1, Field::Dimension(1), "2.123457")
        }
        Length => {
            let id = doc.add_sketch(solid_engine::Plane::Xy);
            doc.sketch_add(
                id,
                solid_engine::Outline::Rect {
                    center: [0., 0.],
                    size: [19.987654322, 20.987654],
                },
            )
            .unwrap();
            let dim = doc
                .sketch_constrain(id, solid_engine::Constraint::Length(1, 19.987654322))
                .unwrap();
            (id, Field::Dimension(dim), "19.987654")
        }
        Row => unreachable!(),
    };
    Seed {
        json: doc.save_snapshot().into_document().to_json(),
        id,
        field,
        road,
        shown: shown.into(),
    }
}

#[derive(Debug, Clone, Copy)]
enum Exit {
    Return,
    Tab,
    Click,
    Save,
    Escape,
}
struct Table {
    cx: Cx,
    app: App,
    place: TempPlace,
    seed: Seed,
    widget: WidgetRef,
    input: TextInputRef,
    target: UiCheckTarget,
    count: usize,
    wrong: usize,
    volumes: std::collections::HashMap<String, f64>,
}

impl Table {
    fn new(seed: Seed) -> Self {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(&seed.json).unwrap();
        app.document_changed(&mut cx);
        click(&mut app, &mut cx, seed.id, false, false, 1);
        if let Field::Dimension(dim) = seed.field {
            assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
            app.pick_label(&mut cx, dim.into(), false, None);
        }
        app.refresh_panels(&mut cx);
        let k = app
            .s
            .shown_fields
            .iter()
            .find(|(_, f, _)| *f == seed.field)
            .unwrap()
            .0;
        let widget = app.ui.widget(&cx, &[k]);
        let input = app.ui.text_input(&cx, &[k]);
        let target = UiCheckTarget::new(&mut cx);
        Self {
            cx,
            app,
            place: TempPlace::new("field-operations"),
            seed,
            widget,
            input,
            target,
            count: 0,
            wrong: 0,
            volumes: Default::default(),
        }
    }
    fn start(&mut self) {
        let Self {
            app,
            cx,
            seed,
            input,
            widget,
            ..
        } = self;
        app.s.disk_version = None;
        app.s.open_document = None;
        app.s.path = Some(self.place.join("case.solid"));
        if app.s.path.as_ref().unwrap().exists() {
            std::fs::remove_file(app.s.path.as_ref().unwrap()).unwrap();
        }
        app.s.doc = Document::from_json(&seed.json).unwrap();
        app.document_changed(cx);
        app.refresh_panels(cx);
        assert_eq!(input.text(), seed.shown, "{:?}", seed.road);
        input.set_text(cx, &seed.shown); // reset widget undo history between cases
        self.target.draw(cx, widget, dvec2(170., 32.));
        focus(app, cx, widget, widget);
        assert!(cx.has_key_focus(input.area()));
    }
    fn send(&mut self, event: Event) {
        send(&mut self.app, &mut self.cx, event)
    }
    fn select(&mut self, a: usize, b: usize) {
        use a11y_tree::{ActionArg, ActionRequest, ActionResult, Actions, NodeId};
        let request = ActionRequest {
            req: 0,
            node: NodeId::widget(self.input.widget_uid().0),
            action: Actions::SET_TEXT_SELECTION,
            arg: ActionArg::Range(a as u32, b as u32),
        };
        let mut field = self.input.borrow_mut().unwrap();
        assert_eq!(
            field.handle_action(&mut self.cx, &request, &mut Scope::empty()),
            ActionResult::Handled
        );
    }
    fn all(&mut self) {
        self.send(key(KeyCode::KeyA, primary(false)))
    }
    fn replace(&mut self, value: &str) {
        self.all();
        self.send(text(value));
        assert_eq!(self.input.text(), value);
    }
    fn remote(&mut self, whole: bool, a: usize, b: usize, t: &str) {
        use a11y_tree::{ActionArg, ActionRequest, Actions, NodeId};
        let (action, arg) = if whole {
            (Actions::SET_VALUE, ActionArg::Text(t.into()))
        } else {
            (
                Actions::REPLACE_TEXT,
                ActionArg::Replace(a as u32, b as u32, t.into()),
            )
        };
        self.send(Event::A11yAction(ActionRequest {
            req: 0,
            node: NodeId::widget(self.input.widget_uid().0),
            action,
            arg,
        }));
    }
    fn finish(&mut self, exit: Exit, last_insert: bool, what: &str) {
        let held = self.input.text();
        let edit = !matches!(exit, Exit::Escape) && (held != self.seed.shown || last_insert);
        if !matches!(exit, Exit::Save) {
            if !matches!(exit, Exit::Click) {
                self.send(key(
                    match exit {
                        Exit::Return => KeyCode::ReturnKey,
                        Exit::Tab => KeyCode::Tab,
                        _ => KeyCode::Escape,
                    },
                    Default::default(),
                ));
            }
            let target = self.app.ui.widget(
                &self.cx,
                if matches!(exit, Exit::Click) {
                    ids!(name)
                } else {
                    ids!(viewport)
                },
            );
            focus(&mut self.app, &mut self.cx, &self.widget, &target);
        }
        let Self { cx, app, seed, .. } = self;
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.input_is_held() {
            assert!(
                std::time::Instant::now() < until,
                "waiting for the dimension before Save: {what}"
            );
            crate::tests::frame_for_asked_field(cx, app);
            send(app, cx, Event::Signal);
            std::thread::yield_now();
        }
        assert!(app.command(cx, Command::Save));
        cx.action(());
        cx.handle_actions();
        while app.input_is_held() {
            assert!(
                std::time::Instant::now() < until,
                "waiting for Save to take the field: {what}"
            );
            crate::tests::frame_for_asked_field(cx, app);
            send(app, cx, Event::Signal);
            std::thread::yield_now();
        }
        crate::tests::wait_for_file(cx, app);
        let path = app.s.path.as_ref().unwrap();
        let bytes = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("{e}: {what} {exit:?} {}", app.status_text()));
        let mut expected = Document::from_json(&seed.json).unwrap();
        if edit {
            crate::fields::apply_field(&mut expected, seed.id, seed.field, &held);
        }
        let wanted = if edit {
            expected.save_snapshot().into_document().to_json()
        } else {
            seed.json.clone()
        };
        let mut right = bytes == wanted;
        let mut volume = None;
        if matches!(seed.road, Angle) && (held == "360" || matches!(exit, Exit::Escape)) {
            let actual = *self.volumes.entry(bytes.clone()).or_insert_with(|| {
                let file = Document::from_json(&bytes).unwrap();
                let mesh = MeshEngine::new()
                    .build(&file.tagged_solid_of(seed.id).unwrap())
                    .unwrap();
                assert!(mesh.exact);
                mesh.volume
            });
            volume = Some(actual);
            right &= (actual - if edit { 72000. } else { 48000. }).abs() < 0.01;
        }
        self.count += 1;
        if !right {
            if self.wrong < 4 {
                eprintln!("WRONG {:?} {what} {exit:?} held={held:?} write={edit} bytes unchanged={} volume={volume:?}",seed.road,bytes==seed.json);
            }
            self.wrong += 1;
        }
    }
}

#[test]
fn bt_empty_operations() {
    let mut total = 0;
    let mut red = 0;
    for road in [Angle, X, Length, Diameter] {
        let mut table = Table::new(seed(road));
        for mode in ["left-back", "right-delete", "empty remote"] {
            for exit in [Exit::Return, Exit::Tab, Exit::Click, Exit::Save] {
                table.start();
                if mode == "empty remote" {
                    table.remote(false, 0, 0, "")
                } else {
                    table.all();
                    let left = mode == "left-back";
                    table.send(key(
                        if left {
                            KeyCode::ArrowLeft
                        } else {
                            KeyCode::ArrowRight
                        },
                        Default::default(),
                    ));
                    table.send(key(
                        if left {
                            KeyCode::Backspace
                        } else {
                            KeyCode::Delete
                        },
                        Default::default(),
                    ));
                }
                assert_eq!(table.input.text(), table.seed.shown);
                table.finish(exit, false, mode);
            }
        }
        eprintln!("BT {road:?} {} cells {} faults", table.count, table.wrong);
        total += table.count;
        red += table.wrong;
    }
    assert_eq!(total, 48);
    assert_eq!(red, 0);
}

#[test]
fn changes_back_to_the_given_text() {
    let mut table = Table::new(seed(Angle));
    for (which, insert) in [
        ("append-remove", false),
        ("undo", false),
        ("last digit", true),
        ("cut-paste", true),
        ("identical", true),
        ("redo", false),
        ("same-empty-delete", true),
        ("same-empty-paste", true),
        ("same-empty-remote", true),
        ("composition-cancel", false),
        ("range-remove", false),
        ("sync-remove", false),
        ("sync-insert", true),
    ] {
        let old = table.wrong;
        for exit in [
            Exit::Return,
            Exit::Tab,
            Exit::Click,
            Exit::Save,
            Exit::Escape,
        ] {
            table.start();
            table.select(3, 3);
            let back = key(KeyCode::Backspace, Default::default());
            let undo = key(KeyCode::KeyZ, primary(false));
            match which {
                "append-remove" => {
                    table.send(text("1"));
                    table.send(back);
                }
                "undo" => {
                    table.replace("11");
                    table.send(undo);
                }
                "last digit" => {
                    table.send(back);
                    table.send(text("0"));
                }
                "cut-paste" => {
                    table.all();
                    let cut = TextClipboardEvent::default();
                    table.send(Event::TextCut(cut.clone()));
                    assert_eq!(table.input.text(), "");
                    table.send(Event::TextInput(TextInputEvent {
                        was_paste: true,
                        input: cut.response.borrow().clone().unwrap(),
                        ..Default::default()
                    }));
                }
                "identical" => table.replace("360"),
                "redo" => {
                    table.replace("11");
                    table.remote(true, 0, 0, "360");
                    table.send(undo);
                    assert_eq!(table.input.text(), "11");
                    table.send(key(KeyCode::KeyZ, primary(true)));
                }
                "same-empty-delete" => {
                    table.replace("360");
                    table.send(key(KeyCode::Delete, Default::default()));
                }
                "same-empty-paste" => {
                    table.replace("360");
                    table.send(Event::TextInput(TextInputEvent {
                        was_paste: true,
                        ..Default::default()
                    }));
                }
                "same-empty-remote" => {
                    table.replace("360");
                    table.remote(false, 0, 0, "");
                }
                "composition-cancel" => {
                    for value in ["1", "12", ""] {
                        table.send(Event::TextInput(TextInputEvent {
                            input: value.into(),
                            replace_last: true,
                            ..Default::default()
                        }));
                    }
                }
                "range-remove" => {
                    table.send(text("1"));
                    table.remote(false, 3, 4, "");
                }
                "sync-remove" | "sync-insert" => {
                    table.replace(if insert { "36" } else { "3601" });
                    table.send(sync("360"));
                }
                _ => unreachable!(),
            }
            assert_eq!(table.input.text(), "360", "{which}");
            table.finish(exit, insert, which);
        }
        eprintln!("sequence {which} {} faults", table.wrong - old);
    }
    eprintln!("sequences {} cells {} faults", table.count, table.wrong);
    assert_eq!(table.wrong, 0);
}

fn sync(value: &str) -> Event {
    let end = CharOffset(value.len());
    Event::TextInput(TextInputEvent {
        full_state_sync: Some(FullTextState {
            text: value.into(),
            selection: end..end,
            composition: None,
        }),
        ..Default::default()
    })
}

fn rows() -> Vec<Seed> {
    let mut kinds = std::collections::HashSet::new();
    let mut rows = vec![];
    let shapes = shapes();
    for part in [BRACKET, TWOFAIL, FLANGE, SHAFT, ENCLOSURE, shapes.as_str()] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(part).unwrap();
        app.document_changed(&mut cx);
        for item in Document::from_json(part).unwrap().items() {
            let id = item.id;
            let kind = match item.shape() {
                Some(shape) => format!("shape {:?}", std::mem::discriminant(shape)),
                None => format!("{:?}", std::mem::discriminant(&item.kind)),
            };
            if !kinds.insert(kind) {
                continue;
            }
            match item.kind {
                solid_model::Kind::Pattern { .. } => rows.push(seed(Angle)),
                solid_model::Kind::Sketch(_) => rows.push(seed(Diameter)),
                _ => {
                    click(&mut app, &mut cx, id, false, false, 1);
                    app.refresh_panels(&mut cx);
                    let mut doc = Document::from_json(part).unwrap();
                    let field = app
                        .s
                        .shown_fields
                        .iter()
                        .find_map(|(_, field, shown)| {
                            if shown.parse::<f64>().is_err() {
                                return None;
                            }
                            let mut trial = Document::from_json(part).unwrap();
                            crate::fields::apply_field(&mut trial, id, *field, "12.123456789");
                            if !trial.to_json().contains("12.123456789") {
                                return None;
                            }
                            doc = trial;
                            Some(*field)
                        })
                        .unwrap_or_else(|| panic!("no fractional field of {}", item.name));
                    rows.push(Seed {
                        json: doc.save_snapshot().into_document().to_json(),
                        id,
                        field,
                        shown: "12.123457".into(),
                        road: Row,
                    });
                }
            }
        }
    }
    assert_eq!(rows.len(), 16);
    rows
}

impl Table {
    fn operate(
        &mut self,
        op: Op,
        mods: KeyModifiers,
        caret: usize,
        selection: usize,
        prior: bool,
    ) -> bool {
        let given = self.seed.shown.clone();
        let n = given.len();
        if prior {
            self.replace("11");
            self.replace(&given);
        }
        // The caret is an endpoint of a selection. For All, extend from
        // each original caret to both edges (backwards at the start).
        let at = [0, n / 2, n][caret];
        let (anchor, tip) = match selection {
            0 => (at, at),
            1 => (if at == 0 { 1 } else { at - 1 }, at),
            _ if at == 0 => (n, 0),
            _ => (0, n),
        };
        self.select(anchor, tip);
        let (a, b) = (anchor.min(tip), anchor.max(tip));
        let t = if a == b { "1" } else { &given[a..b] };
        match op {
            Type => self.send(text(t)),
            Paste | EmptyPaste => self.send(Event::TextInput(TextInputEvent {
                input: if matches!(op, Paste) {
                    t.into()
                } else {
                    String::new()
                },
                was_paste: true,
                ..Default::default()
            })),
            Cut => self.send(Event::TextCut(Default::default())),
            Back | Delete => self.send(key(
                if matches!(op, Back) {
                    KeyCode::Backspace
                } else {
                    KeyCode::Delete
                },
                mods,
            )),
            Undo | Redo => {
                self.remote(false, a, b, "4");
                if matches!(op, Redo) {
                    self.remote(true, 0, 0, &given);
                }
                self.send(key(KeyCode::KeyZ, primary(false)));
                if matches!(op, Redo) {
                    self.send(key(KeyCode::KeyZ, primary(true)));
                }
                assert_eq!(self.input.text(), given, "{op:?}");
            }
            Preview | Commit | Cancel => {
                self.send(Event::TextInput(TextInputEvent {
                    input: "1".into(),
                    replace_last: true,
                    ..Default::default()
                }));
                self.send(Event::TextInput(TextInputEvent {
                    input: if matches!(op, Cancel) {
                        String::new()
                    } else {
                        t.into()
                    },
                    replace_last: !matches!(op, Commit),
                    ..Default::default()
                }));
            }
            Replace => self.send(Event::TextInput(TextInputEvent {
                input: t.into(),
                replace_range: Some((CharOffset(a), CharOffset(b))),
                ..Default::default()
            })),
            External => self.send(Event::TextRangeReplace(TextRangeReplaceEvent {
                start: a,
                end: b,
                text: t.into(),
                replaced_text: None,
                fallback_to_insert: false,
            })),
            Sync => self.send(sync(&given)),
            Set => self.remote(true, 0, 0, &given),
            Remote => self.remote(false, a, b, t),
            EmptyRemote => self.remote(false, tip, tip, ""),
        }
        // Empty operations keep the preceding change. Removing, undoing
        // or redoing back to the given text supplies no new characters.
        match op {
            Type | Paste | Preview | Commit | Replace | External | Set | Remote => true,
            Cancel | Undo | Redo => false,
            Back | Delete | Cut | EmptyPaste | Sync | EmptyRemote => prior,
        }
    }
}

#[test]
fn operation_by_selection_row_and_exit() {
    let (mut count, mut wrong) = (0, 0);
    for seed in rows() {
        let mut t = Table::new(seed);
        for (op, mods) in operations() {
            for caret in 0..3 {
                for selection in 0..3 {
                    for case in 0..9 {
                        t.start();
                        let exit = [
                            Exit::Return,
                            Exit::Tab,
                            Exit::Click,
                            Exit::Return,
                            Exit::Tab,
                            Exit::Click,
                            Exit::Tab,
                            Exit::Return,
                            Exit::Escape,
                        ][case];
                        let last = match case {
                            6 => false,
                            7 => {
                                t.all();
                                false
                            }
                            _ => t.operate(op, mods, caret, selection, case < 3),
                        };
                        t.finish(
                            exit,
                            last,
                            &format!(
                                "{op:?} {mods:?} caret={caret} selection={selection} case={case}"
                            ),
                        );
                    }
                }
            }
        }
        eprintln!(
            "{} {:?} {} cells {} faults",
            t.app.s.doc.item(t.seed.id).unwrap().name,
            t.seed.road,
            t.count,
            t.wrong
        );
        count += t.count;
        wrong += t.wrong;
    }
    eprintln!("operations {count} cells {wrong} faults");
    assert_eq!(wrong, 0);
}
