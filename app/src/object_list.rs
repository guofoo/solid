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
        pick_mark := SolidView{visible: false width: 4 height: Fill draw_bg.color: #xc18232}
        View{
            width: 28 height: Fill align: Align{y: 0.5}
            shown := CheckBox{text: ""}
        }
        chip := RoundedView{
            width: 12 height: 12
            draw_bg.color: #x888888
            draw_bg.border_radius: 3.0
        }
        // A caption longer than the row ends with an ellipsis; the row's panel carries the whole
        // name and its notice (smalls2 A, rule 4: the row was cut inside a word with no sign).
        View{
            width: Fill height: 26
            name := ButtonFlatter{
                width: Fill height: 26
                text: ""
                align: Align{x: 0.0 y: 0.5}
                label_walk: Walk{width: Fill height: Fit}
                draw_text +: {color: #x1f2937 color_hover: #x111827 color_down: #x111827
                    max_lines: 1 text_overflow: TextOverflow.Ellipsis}
            }
        }
        construction := Label{visible: false width: Fit height: Fit draw_text.color: #x46556a}
        notice_mark := Label{visible: false width: Fit height: Fit text: "(notice)" draw_text.color: #x884210}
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
            ItemRemoving := RowBase{draw_bg.color: #xf5d6d1}
            ItemPicked := RowBase{draw_bg.color: #xf7dbac}
            ItemSelected := RowBase{draw_bg.color: #xd6e4fb}
        }
    }
}

/// One row as the app describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRow {
    /// Keep the state alongside the rendered caption for the window oracles.
    #[cfg(test)]
    pub(crate) mark: crate::combine::tree::Mark,
    pub id: u64,
    pub name: String,
    pub notice: bool,
    /// The construction beside the caption, independent of the selectable name.
    pub construction: &'static str,
    pub build_note: Option<&'static str>,
    pub depth: usize,
    pub heading: bool,
    pub bar: bool,
    pub rolled_back: bool,
    pub color: [u8; 3],
    pub visible: bool,
    pub visibility_box: bool,
    pub selected: bool,
    pub picked: bool,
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
    picked: Vec<(u64, bool)>,
    #[rust]
    removing: Vec<u64>,
    #[rust]
    deepest: usize,
    #[rust]
    name_press: Option<(u64, u32)>,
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
                    let template = rows::row_template(row, &self.removing);
                    let item = list.item(cx, item_id, template);
                    if let Some(mut row_view) = item.borrow_mut::<View>() {
                        row_view.layout.padding.left = row_indent(row.depth, self.deepest);
                    }
                    item.widget(cx, ids!(pick_mark)).set_visible(cx, row.selected && row.picked);
                    item.widget(cx, ids!(rollback_bar)).set_visible(cx, row.bar);
                    item.widget(cx, ids!(notice_mark)).set_visible(cx, row.notice);
                    if let Some(mut content) = item.view(cx, ids!(content)).borrow_mut() {
                        content.walk.height = Size::Fixed(if row.bar { 27. } else { 30. });
                    }
                    let note = item.label(cx, ids!(build_note));
                    note.set_text(cx, row.build_note.unwrap_or_default());
                    note.set_visible(cx, row.build_note.is_some());
                    let construction = item.label(cx, ids!(construction));
                    construction.set_text(cx, row.construction);
                    construction.set_visible(cx, !row.construction.is_empty());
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
            self.name_press = None;
            let list = self.view.portal_list(cx, ids!(list));
            if let Some(index) = list.item_at(cx, mouse.abs) {
                if let Some((_, row)) = list.get_item(index) {
                    let area = row.button(cx, ids!(name)).area();
                    // The press's claim is not the button's draw area on the running app (seen
                    // on the window: the name never matched), so the area's own hit decides.
                    if mouse.button == MouseButton::PRIMARY && !area.is_empty() {
                        if let Hit::FingerDown(down) = event.hits(cx, area) {
                            self.name_press = self.rows.get(index).map(|row| (row.id, down.tap_count));
                        }
                    }
                }
            }
        }
    }
}

mod rows;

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

#[cfg(test)]
impl ObjectListRef {
    // The platform's private tap counter isn't advanced in a windowless Cx.
    // Supply its second press, leaving the name button and list dispatch intact.
    pub(crate) fn second_name_press(&self, id: u64) {
        self.borrow_mut().unwrap().name_press = Some((id, 2));
    }
}
