//! The document tree, with an indented colour and name for every item and visibility boxes on roots.
//!
//! The app gives it rows ([`ObjectRow`]) and reads clicks from the rows' own widgets; the list
//! holds no document state of its own.

use makepad_widgets::*;
use std::collections::HashMap;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    let RowBase = SolidView{
        width: Fill height: Fit
        flow: Down
        rollback_bar := SolidView{width: Fill height: 3 draw_bg.color: #x296393 visible: false}
        content := View{width: Fill height: 30 flow: Right spacing: 4
        align: Align{y: 0.5}
        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
        View{
            width: 28 height: Fill align: Align{y: 0.5}
            shown := CheckBox{text: ""}
        }
        chip := RoundedView{
            width: 12 height: 12
            draw_bg.color: #x888888
            draw_bg.border_radius: 3.0
        }
        ScrollXView{
            width: Fill height: 26
            name := ButtonFlatter{
                width: Fit{min: "100%"} height: 26
                text: ""
                align: Align{x: 0.0 y: 0.5}
                draw_text +: {color: #x1f2937 color_hover: #x111827 color_down: #x111827}
            }
        }
        }
        View{width: Fill height: Fit padding: Inset{left: 50 right: 6}
            build_note := Label{visible: false width: Fill height: Fit draw_text.color: #x6b7280}
        }
        draw_bg.color: #xf8f9fb
    }

    mod.widgets.ObjectListBase = #(ObjectList::register_widget(vm))
    mod.widgets.ObjectList = set_type_default() do mod.widgets.ObjectListBase{
        width: Fill
        height: Fill
        list := PortalList{
            emit_item_actions: true
            width: Fill
            height: Fill
            scroll_bar: ScrollBar{}
            Item := RowBase{}
            ItemSelected := RowBase{draw_bg.color: #xd6e4fb}
        }
    }
}

/// One row as the app describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRow {
    pub id: u64,
    pub name: String,
    pub build_note: Option<&'static str>,
    pub depth: usize,
    pub heading: bool,
    pub bar: bool,
    pub rolled_back: bool,
    pub color: [u8; 3],
    pub visible: bool,
    pub visibility_box: bool,
    pub selected: bool,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ObjectList {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<ObjectRow>,
    #[rust]
    row_indices: HashMap<(u64, bool), usize>,
    #[rust]
    selected: Vec<(u64, bool)>,
    #[rust]
    deepest: usize,
    #[rust]
    double_pressed: Option<u64>,
}

impl Widget for ObjectList {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = step.as_portal_list().borrow_mut() {
                list.set_item_range(cx, 0, self.rows.len());
                while let Some(item_id) = list.next_visible_item(cx) {
                    let Some(row) = self.rows.get(item_id) else {
                        continue;
                    };
                    let template = if row.selected { id!(ItemSelected) } else { id!(Item) };
                    let item = list.item(cx, item_id, template);
                    if let Some(mut row_view) = item.borrow_mut::<View>() {
                        row_view.layout.padding.left = row_indent(row.depth, self.deepest);
                    }
                    item.widget(cx, ids!(rollback_bar)).set_visible(cx, row.bar);
                    if let Some(mut content) = item.view(cx, ids!(content)).borrow_mut() {
                        content.walk.height = Size::Fixed(if row.bar { 27. } else { 30. });
                    }
                    let note = item.label(cx, ids!(build_note));
                    note.set_text(cx, row.build_note.unwrap_or_default());
                    note.set_visible(cx, row.build_note.is_some());
                    item.widget(cx, ids!(shown)).set_visible(cx, row.visibility_box);
                    item.check_box(cx, ids!(shown)).set_active(cx, row.visible, Animate::No);
                    let mut name = item.button(cx, ids!(name));
                    name.set_text(cx, &row.name);
                    let ink = if row.rolled_back { vec4(0.42,0.44,0.47,1.) } else { vec4(0.12,0.16,0.22,1.) };
                    script_apply_eval!(cx, name, { draw_text +: {color: #(ink)} });
                    let color = vec4(row.color[0] as f32 / 255.0, row.color[1] as f32 / 255.0, row.color[2] as f32 / 255.0, 1.0);
                    let mut chip = item.view(cx, ids!(chip));
                    script_apply_eval!(cx, chip, {
                        draw_bg +: {color: #(color)}
                    });
                    item.draw_all_unscoped(cx);
                }
            }
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        // PortalList reports taps on bare rows. The name button takes its own
        // press, so read the native tap count from its already captured area.
        if let Event::MouseDown(mouse) = event {
            self.double_pressed = None;
            let list = self.view.portal_list(cx, ids!(list));
            if let Some(index) = list.item_at(cx, mouse.abs) {
                if let Some((_, row)) = list.get_item(index) {
                    let area = row.button(cx, ids!(name)).area();
                    // The press's claim is not the button's draw area on the running app (seen
                    // on the window: the name never matched), so the area's own hit decides.
                    if mouse.button == MouseButton::PRIMARY && !area.is_empty() {
                        if matches!(event.hits(cx, area), Hit::FingerDown(down) if down.tap_count == 2) {
                            self.double_pressed = self.rows.get(index).map(|row| row.id);
                        }
                    }
                }
            }
        }
    }
}

impl ObjectListRef {
    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<ObjectRow>) {
        if let Some(mut inner) = self.borrow_mut() {
            if inner.rows != rows {
                inner.deepest = rows.iter().map(|r| r.depth).max().unwrap_or(0);
                inner.row_indices = rows.iter().enumerate().map(|(i, row)| ((row.id, row.heading), i)).collect();
                inner.selected = rows.iter().filter(|row| row.selected).map(|row| (row.id, row.heading)).collect();
                inner.rows = rows;
                inner.view.redraw(cx);
            }
        }
    }

    pub fn set_selection(&self, cx: &mut Cx, ids: &[(u64, bool)]) {
        let Some(mut inner) = self.borrow_mut() else { return };
        if inner.selected == ids { return; }
        for id in std::mem::take(&mut inner.selected) {
            if let Some(&i) = inner.row_indices.get(&id) { inner.rows[i].selected = false; }
        }
        for id in ids {
            if let Some(&i) = inner.row_indices.get(id) { inner.rows[i].selected = true; }
        }
        inner.selected.extend_from_slice(ids);
        inner.view.redraw(cx);
    }

    /// The rows the tree draws lit, as it draws them.
    #[cfg(test)]
    pub fn lit_rows(&self) -> Vec<ObjectRow> {
        self.borrow().map(|inner| inner.rows.iter().filter(|row| row.selected).cloned().collect()).unwrap_or_default()
    }

    pub fn name_double_clicked(&self, id: u64) -> bool {
        self.borrow_mut().is_some_and(|mut list| list.double_pressed.take() == Some(id))
    }

    /// The item shown in row `index`.
    pub fn target(&self, index: usize) -> Option<(u64, bool)> {
        self.borrow().and_then(|inner| inner.rows.get(index).map(|row| (row.id, row.heading)))
    }
}

fn row_indent(depth: usize, deepest: usize) -> f64 {
    let step = if deepest <= 5 { 16. } else { 48. / deepest as f64 };
    step * depth as f64
}

#[cfg(test)]
#[test]
fn a_ten_level_tree_leaves_room_for_names_and_keeps_depths_distinct() {
    let indents = (0..=10).map(|depth| row_indent(depth, 10)).collect::<Vec<_>>();
    assert!(indents[10] <= 64., "indent consumes {} points of the 230-point panel", indents[10]);
    assert!(indents.windows(2).all(|pair| pair[1] > pair[0]));
    assert_eq!(row_indent(3, 5), 48.);
}
