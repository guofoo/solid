//! The whole window as a person meets it (N-633): drawn at 1400 by 1400 points, pressed where a
//! control is drawn, keys given as the platform gives them (the key goes down, its character is
//! typed, the key comes up), the platform's turn taken after each input (the focus asked for
//! lands and the widgets are told, the actions go to the window).
use super::*;
use crate::tests::temp_place::TempPlace;

pub(super) struct Win {
    pub(super) cx: Cx,
    pub(super) app: App,
    pub(super) place: TempPlace,
    pub(super) path: PathBuf,
    clock: f64,
    /// The sketch worker's test gate, held shut until `release` (`App::dimension_gate`).
    pub(super) release: Option<std::sync::mpsc::Sender<()>>,
    /// What a row keeps alive while it runs (another copy's claim on a file).
    pub(super) keep: Vec<Box<dyn std::any::Any>>,
}

impl Win {
    /// `doc` saved to a file of its own and opened from it, as Open opens it.
    pub(super) fn open(doc: &mut Document, worker: bool) -> Win {
        let place = TempPlace::new("focus-held");
        let path = place.join("part.solid");
        doc.save(&path).unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        if worker { app.s.worker = Some(crate::replies::display_worker()); }
        app.open_from(&mut cx, path.clone());
        crate::tests::wait_for_file(&mut cx, &mut app);
        if worker { crate::refresh::tests::round(&mut app, &mut cx); }
        let mut win = Win { cx, app, place, path, clock: 10., release: None, keep: Vec::new() };
        win.draw();
        win
    }

    /// The platform's turn after an input, until nothing more happens.
    pub(super) fn settle(&mut self, mut actions: ActionsBuf) {
        for _ in 0..100 {
            let prev = self.cx.key_focus();
            self.cx.action(());
            self.cx.handle_actions();
            let focus = self.cx.key_focus();
            if focus != prev {
                let event = Event::KeyFocus(KeyFocusEvent { prev, focus });
                let mut moved = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
                moved.extend(std::mem::take(&mut actions));
                actions = moved;
            }
            if actions.is_empty() {
                if focus == prev { break; }
                continue;
            }
            let event = Event::Actions(std::mem::take(&mut actions));
            actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        }
        if self.app.s.file.is_some() {
            crate::tests::wait_for_file(&mut self.cx, &mut self.app);
            // The platform's turn after the file's answer: a focus the answer asked for lands.
            self.settle(ActionsBuf::new());
        }
    }

    pub(super) fn event(&mut self, event: Event) {
        let actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        self.settle(actions);
    }

    /// A frame: the window drawn as a test window of 1400 by 1400 points, tall enough for the
    /// longest form of the properties.
    pub(super) fn draw(&mut self) {
        for window in self.cx.windows.id_iter().collect::<Vec<_>>() {
            let geom = &mut self.cx.windows[window].window_geom;
            geom.inner_size = dvec2(1400., 1400.);
            geom.dpi_factor = 1.;
        }
        self.cx.redraw_all();
        let event = Event::Draw(std::mem::take(&mut self.cx.new_draw_event));
        let actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        self.settle(actions);
    }

    /// A key pressed and let go, with its character typed between when it has one.
    pub(super) fn key(&mut self, key: Key) {
        let (key_code, logo, shift, text) = key.parts();
        let modifiers = KeyModifiers { logo: logo && cfg!(target_os = "macos"), control: logo && !cfg!(target_os = "macos"), shift, ..Default::default() };
        let press = KeyEvent { key_code, modifiers, is_repeat: false, time: self.tick() };
        self.event(Event::KeyDown(press.clone()));
        if let Some(text) = text {
            self.event(Event::TextInput(TextInputEvent { input: text.to_owned(), ..Default::default() }));
        }
        self.event(Event::KeyUp(press));
    }

    pub(super) fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.key(Key::Char(c));
        }
    }

    fn tick(&mut self) -> f64 {
        self.clock += 1.;
        self.clock
    }

    /// The sketch worker's answers held until `release`: an edit asked now waits, and the window
    /// holds the input that follows it.
    pub(super) fn hold_sketch_worker(&mut self) {
        let (release, gate) = std::sync::mpsc::channel();
        self.app.dimension_gate = Some(gate);
        self.release = Some(release);
    }

    /// The sketch worker let go, its answer taken and the input held behind it given back, as
    /// the window takes them (its signal, then a frame), until nothing is held.
    pub(super) fn release(&mut self) {
        if let Some(release) = self.release.take() { let _ = release.send(()); }
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.dimension_edit.is_some() || self.app.input_is_held() {
            assert!(std::time::Instant::now() < deadline, "waiting for the sketch worker's answer and the input it held");
            let actions = self.cx.capture_actions(|cx| { self.app.handle_signal(cx); self.app.replay_deferred_input(cx); });
            self.settle(actions);
            self.draw();
            std::thread::yield_now();
        }
    }

    /// The press alone, the button kept down.
    pub(super) fn press_down(&mut self, abs: DVec2) {
        let time = self.tick();
        self.press_at(abs, time);
    }

    pub(super) fn press_up(&mut self, abs: DVec2) {
        let time = self.tick();
        self.release_at(abs, time);
    }

    /// An accessibility client's request to set a field's text, as a screen reader sends it.
    pub(super) fn set_value(&mut self, key: LiveId, text: &str) {
        use a11y_tree::{ActionArg, ActionRequest, Actions, NodeId};
        let uid = self.app.ui.text_input(&self.cx, &[key]).widget_uid();
        self.event(Event::A11yAction(ActionRequest { req: 0, node: NodeId::widget(uid.0), action: Actions::SET_VALUE, arg: ActionArg::Text(text.into()) }));
    }

    /// A press and release with the primary button at `abs`, as the window delivers them.
    pub(super) fn click_at(&mut self, abs: DVec2) {
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let time = self.tick();
        self.event(Event::MouseMove(MouseMoveEvent { abs, window_id, modifiers: Default::default(), time, handled: Default::default(), lock_delta: Default::default() }));
        self.press_at(abs, time);
        self.release_at(abs, time + 0.05);
    }

    /// Two quick presses at `abs`, a double click.
    pub(super) fn double_click_at(&mut self, abs: DVec2) {
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let time = self.tick();
        self.event(Event::MouseMove(MouseMoveEvent { abs, window_id, modifiers: Default::default(), time, handled: Default::default(), lock_delta: Default::default() }));
        for t in [time, time + 0.1] {
            self.press_at(abs, t);
            self.release_at(abs, t + 0.02);
        }
    }

    /// The press as the host gives it: its book of the button (which a release ends, so that the
    /// next press is hit-tested afresh rather than given to the widget the last one captured),
    /// then the press to the window.
    fn press_at(&mut self, abs: DVec2, time: f64) {
        use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, StudioToApp};
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let button = MouseButton::PRIMARY;
        self.cx.dispatch_studio_msg(StudioToApp::MouseDown(RemoteMouseDown { x: abs.x, y: abs.y, time, button_raw_bits: button.bits(), ..Default::default() }), window_id, DVec2::default());
        self.event(Event::MouseDown(MouseDownEvent { abs, button, window_id, modifiers: Default::default(), handled: Default::default(), time }));
    }

    /// The release to the window, then the host's end of the press (the widget's capture of it).
    fn release_at(&mut self, abs: DVec2, time: f64) {
        use makepad_widgets::makepad_platform::studio::{RemoteMouseUp, StudioToApp};
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let button = MouseButton::PRIMARY;
        self.event(Event::MouseUp(MouseUpEvent { abs, button, window_id, modifiers: Default::default(), time }));
        self.cx.dispatch_studio_msg(StudioToApp::MouseUp(RemoteMouseUp { x: abs.x, y: abs.y, time, button_raw_bits: button.bits(), ..Default::default() }), window_id, DVec2::default());
    }

    /// A sketch's dimension opened by a double click on its label, where the view draws it.
    pub(super) fn open_label(&mut self, id: u32) {
        self.draw();
        let plate = self.app.ui.solid_viewport(&self.cx, ids!(viewport)).label_plate(u64::from(id))
            .unwrap_or_else(|| panic!("label {id} is not drawn: {}", self.app.status_text()));
        self.double_click_at(plate.center());
    }

    /// The middle of a widget as it was last drawn.
    pub(super) fn centre(&self, key: LiveId) -> DVec2 {
        let rect = self.app.ui.widget(&self.cx, &[key]).area().rect(&self.cx);
        assert!(rect.size.x > 0. && rect.size.y > 0., "{key} is not drawn");
        rect.center()
    }

    /// A widget pressed where it is drawn (the frame a person sees first).
    pub(super) fn click(&mut self, key: LiveId) {
        self.draw();
        let at = self.centre(key);
        self.click_at(at);
    }

    /// A button pressed as its own click action tells it (a toolbar or a bar's button).
    pub(super) fn press(&mut self, button: &[LiveId]) {
        let uid = self.app.ui.button(&self.cx, button).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
        self.settle(actions);
    }

    /// A row of the tree clicked, once or twice, as the tree delivers it.
    pub(super) fn tree_row(&mut self, item: ItemId, twice: bool) {
        let actions = self.cx.capture_actions(|cx| self.app.apply_action_batch(cx, &ActionsBuf::new(), false,
            Some(vec![crate::actions::TreeInput::Pick(item, false, false, false)])));
        self.settle(actions);
        if twice {
            let actions = self.cx.capture_actions(|cx| self.app.apply_action_batch(cx, &ActionsBuf::new(), false,
                Some(vec![crate::actions::TreeInput::Pick(item, false, false, true)])));
            self.settle(actions);
        }
    }

    /// The tree's menu on a row, and its entry `name` chosen.
    pub(super) fn tree_menu(&mut self, item: ItemId, name: &str) {
        let tree = self.app.ui.object_list(&self.cx, ids!(object_list));
        let index = (0..self.app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((item, false))).unwrap();
        let uid = tree.portal_list(&self.cx, ids!(list)).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, PortalListAction::ItemContextMenu { item_id: index, abs: dvec2(60., 210.) }));
        self.settle(actions);
        let menu = self.app.ui.widget(&self.cx, ids!(tree_menu));
        let entry = menu.borrow::<crate::tree_menu::TreeMenu>().unwrap().entry_index(name);
        let actions = self.cx.capture_actions(|cx| cx.widget_action(menu.widget_uid(), crate::tree_menu::MenuAction::Chosen(entry)));
        self.settle(actions);
    }

    /// The view's own action, as the view hands it to the window.
    pub(super) fn view_action(&mut self, action: solid_viewport::ViewportAction) {
        let uid = self.app.ui.widget(&self.cx, ids!(viewport)).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, action));
        self.settle(actions);
    }

    /// The key focus given to a widget's area as a press there gives it.
    pub(super) fn focus_to(&mut self, key: LiveId) {
        let area = self.app.ui.widget(&self.cx, &[key]).area();
        self.cx.set_key_focus_from_user(area);
        self.settle(ActionsBuf::new());
    }

    /// Whom the key focus is with, by name.
    pub(super) fn focus(&self) -> String {
        let focus = self.cx.key_focus();
        if focus.is_empty() { return "none".into(); }
        if self.app.ui.widget(&self.cx, ids!(viewport)).area() == focus { return "the view".into(); }
        for (key, kind) in super::declared() {
            if self.app.ui.widget(&self.cx, &[key]).area() == focus { return format!("{key} ({kind})"); }
        }
        "another widget".into()
    }

    pub(super) fn holds(&self, key: LiveId) -> bool {
        self.cx.has_key_focus(self.app.ui.widget(&self.cx, &[key]).area())
    }

    pub(super) fn text(&self, key: LiveId) -> String {
        self.app.ui.text_input(&self.cx, &[key]).text()
    }

    pub(super) fn shown(&self, key: LiveId) -> bool {
        let rect = self.app.ui.widget(&self.cx, &[key]).area().rect(&self.cx);
        self.app.ui.widget(&self.cx, &[key]).visible() && rect.size.x > 0. && rect.size.y > 0.
    }

    /// What a key must not change: the document (the text Save writes), the tool, the view and
    /// the selection.
    pub(super) fn seen(&self) -> Seen {
        let s = &self.app.s;
        let doc = s.doc.to_json();
        let editor = s.editor.as_ref();
        let tool = format!(
            "tool {:?}, sketch {:?} {:?} copy {:?}, feature form {:?}, section {}, dimensions {}, menu {:?}, measuring {}",
            s.tool,
            editor.map(|e| e.id),
            editor.map(|e| e.drawing.tool),
            editor.and_then(|e| e.pending_copy),
            s.feature_pick.is_some(),
            s.view_section().is_some(),
            self.app.inspector.is_some(),
            self.app.open_menu_target(&self.cx),
            s.measuring(),
        );
        let view = format!(
            "{:?} fit later {}",
            self.app.ui.solid_viewport(&self.cx, ids!(viewport)).camera_for_test(),
            s.fit_when_shown
        );
        let selected = format!(
            "rows {:?}, props {:?}, picked {:?}",
            s.inputs().rows(),
            s.props_item,
            editor.map(|e| e.picked.clone()),
        );
        Seen { doc, tool, view, selected }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Seen {
    pub(super) doc: String,
    pub(super) tool: String,
    pub(super) view: String,
    pub(super) selected: String,
}

impl Seen {
    /// What differs, in words; empty when nothing does.
    pub(super) fn changed(&self, after: &Seen) -> Vec<String> {
        let mut out = Vec::new();
        if self.doc != after.doc { out.push("the document".to_owned()); }
        if self.tool != after.tool { out.push(format!("the tool ({} -> {})", self.tool, after.tool)); }
        if self.view != after.view { out.push("the view".to_owned()); }
        if self.selected != after.selected { out.push(format!("the selection ({} -> {})", self.selected, after.selected)); }
        out
    }
}

/// The keys of the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Key {
    Backspace,
    Delete,
    Return,
    Escape,
    Undo,
    Redo,
    Tab,
    ShiftTab,
    /// A letter or digit, typed.
    Char(char),
}

impl Key {
    fn parts(self) -> (KeyCode, bool, bool, Option<String>) {
        match self {
            Key::Backspace => (KeyCode::Backspace, false, false, None),
            Key::Delete => (KeyCode::Delete, false, false, None),
            Key::Return => (KeyCode::ReturnKey, false, false, None),
            Key::Escape => (KeyCode::Escape, false, false, None),
            Key::Undo => (KeyCode::KeyZ, true, false, None),
            Key::Redo => (KeyCode::KeyZ, true, true, None),
            Key::Tab => (KeyCode::Tab, false, false, None),
            Key::ShiftTab => (KeyCode::Tab, false, true, None),
            Key::Char(c) => {
                const LETTERS: [KeyCode; 26] = [KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE,
                    KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL,
                    KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS,
                    KeyCode::KeyT, KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ];
                let code = match c {
                    'a'..='z' | 'A'..='Z' => LETTERS[(c.to_ascii_lowercase() as u8 - b'a') as usize],
                    '0' => KeyCode::Key0, '1' => KeyCode::Key1, '2' => KeyCode::Key2, '3' => KeyCode::Key3,
                    '4' => KeyCode::Key4, '5' => KeyCode::Key5, '6' => KeyCode::Key6, '7' => KeyCode::Key7,
                    '8' => KeyCode::Key8, '9' => KeyCode::Key9, '.' => KeyCode::Period, '-' => KeyCode::Minus,
                    ' ' => KeyCode::Space,
                    other => panic!("no key for {other}"),
                };
                (code, false, false, Some(c.to_string()))
            }
        }
    }
}
