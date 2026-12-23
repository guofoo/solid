//! The Properties panel's readouts container (`measure`, `body_mass`, `mass_note`, `build_state`).
//!
//! Keeps `main`'s exact 184 px layout (`42 + 26 + 42 + 74`, or `26 + 158` when a failure hides
//! the size and mass slots) whenever every text fits its base slot (Law 1 & Law 3). Whenever any
//! readout wraps beyond its base capacity, that slot grows by exact whole text rows so no line is
//! ever cut off (Law 2). While the same item stays selected at the same panel width, no slot
//! shrinks, so settling from preview to final can only grow the panel once and never jumps fields
//! upward (Law 4; propswrap1 round 2, N-650, N-653).

use makepad_widgets::*;
use solid_model::ItemId;

const BASE_SIZE_H: f64 = 42.0;
const BASE_MASS_H: f64 = 20.0;
const BASE_NOTE_H: f64 = 42.0;
const BASE_STATE_H: f64 = 74.0;
const BASE_STATE_FAILED_H: f64 = 158.0;
const DEFAULT_ROW_STEP: f64 = 19.2;
const REBUILD_SPACING: f64 = 4.0;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.ReadoutBoxBase = #(ReadoutBox::register_widget(vm))
    mod.widgets.ReadoutBox = set_type_default() do mod.widgets.ReadoutBoxBase{
        width: Fill height: Fit flow: Down
    }
}

#[derive(Default, Clone, Copy)]
struct Hold {
    item: Option<ItemId>,
    width_half_px: i32,
    extra: [usize; 4],
    extra_total: usize,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ReadoutBox {
    #[deref]
    pub view: View,
    #[rust]
    item: Option<ItemId>,
    #[rust]
    hold: Option<Hold>,
    #[rust]
    rebuild_width: f64,
    // `measure`, `mass_note` and `build_state` live inside `ScrollBars` slots and draw at the
    // full slot width (inset 0); `body_mass` sits directly in `ReadoutBox` (inset 6). Starting
    // with the drawn insets means Frame 1 counts the same rows as every later frame (propsrows1).
    #[rust([0.0, 6.0, 0.0, 0.0])]
    insets: [f64; 4],
}

impl ReadoutBox {
    /// Record which document item Properties is showing. Switching items releases any grown
    /// high-water slot height so the newly selected item starts from `main`'s 184 px baseline.
    pub fn set_item(&mut self, item: Option<ItemId>) {
        if self.item != item {
            self.item = item;
            self.hold = None;
        }
    }

    fn rebuild_width_now(&self, cx: &mut Cx) -> f64 {
        if self.rebuild_width > 0.0 {
            return self.rebuild_width;
        }
        let button = self.view.button(cx, ids!(rebuild));
        let (fixed_w, pad_and_margin_x) = button
            .borrow_mut()
            .map(|mut inner| {
                let walk = inner.walk(cx);
                let margin_x = walk.margin.left + walk.margin.right;
                if let Size::Fixed(w) = walk.width {
                    return (Some(w + margin_x), 0.0);
                }
                let pad_x = cx.with_vm(|vm| {
                    let val = inner.script_to_value(vm);
                    let Some(obj) = val.as_object() else {
                        return 0.0;
                    };
                    let pad_val =
                        vm.bx.heap.value(obj, id!(padding).into(), vm.thread().trap.pass());
                    let inset = Inset::script_from_value(vm, pad_val);
                    inset.left + inset.right
                });
                (None, pad_x + margin_x)
            })
            .unwrap_or((None, 0.0));
        if let Some(w) = fixed_w {
            return w;
        }
        let measured = button.borrow().map(|inner| {
            let scale = inner.draw_text.font_scale as f64;
            let text_w = inner
                .draw_text
                .layout(cx, 0., 0., None, false, Align::default(), inner.text.as_ref())
                .size_in_lpxs
                .width as f64
                * scale;
            text_w + pad_and_margin_x
        });
        measured.unwrap_or(0.0)
    }

    fn row_step(&self, cx: &mut Cx) -> f64 {
        for path in [ids!(measure), ids!(build_state), ids!(body_mass)] {
            let label = self.view.label(cx, path);
            let step = label.borrow().map(|inner| {
                let scale = inner.draw_text.font_scale as f64;
                let one = inner
                    .draw_text
                    .layout(cx, 0., 0., None, false, Align::default(), "A")
                    .size_in_lpxs
                    .height as f64;
                let two = inner
                    .draw_text
                    .layout(cx, 0., 0., None, false, Align::default(), "A\nB")
                    .size_in_lpxs
                    .height as f64;
                (two - one) * scale
            });
            if let Some(step) = step {
                if step > 1.0 {
                    return step;
                }
            }
        }
        DEFAULT_ROW_STEP
    }

    fn label_rows(&self, cx: &mut Cx, path: &[LiveId], slot_width: f64, inset: f64) -> usize {
        let label = self.view.label(cx, path);
        let text = label.text();
        if text.is_empty() {
            return 0;
        }
        let Some(inner) = label.borrow() else {
            return 0;
        };
        let avail_w = (slot_width - inset).max(1.0);
        inner
            .draw_text
            .layout(cx, 0., 0., Some(avail_w as f32), true, Align::default(), &text)
            .rows
            .len()
    }
}

impl Widget for ReadoutBox {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let outer_w = match walk.width {
            Size::Fixed(w) => w,
            _ => cx.turtle().inner_width(),
        };
        let content_w = (outer_w
            - self.view.layout.padding.left
            - self.view.layout.padding.right)
            .max(1.0);
        let step = self.row_step(cx);

        let size_vis = self.view.widget(cx, ids!(size_note_slot)).visible();
        let note_slot_vis = self.view.widget(cx, ids!(mass_note_slot)).visible();
        let failed = !size_vis && !note_slot_vis;

        let measure_vis = size_vis && self.view.widget(cx, ids!(measure)).visible();
        let note_vis = note_slot_vis && self.view.widget(cx, ids!(mass_note)).visible();
        let rebuild_vis = self.view.widget(cx, ids!(rebuild)).visible();
        let used_rb = if rebuild_vis {
            let measured_rb = self.view.widget(cx, ids!(rebuild)).area().rect(cx).size.x;
            if measured_rb > 0.0 {
                self.rebuild_width = measured_rb;
            }
            self.rebuild_width_now(cx)
        } else {
            0.0
        };
        let rebuild_spacing = self
            .view
            .view(cx, ids!(build_state_row))
            .borrow()
            .map(|row| row.layout.spacing)
            .unwrap_or(REBUILD_SPACING);
        let rebuild_reserve = if rebuild_vis {
            used_rb + rebuild_spacing
        } else {
            0.0
        };
        let state_slot_w = (content_w - rebuild_reserve).max(1.0);

        let rows_measure = if measure_vis {
            self.label_rows(cx, ids!(measure), content_w, self.insets[0])
        } else {
            0
        };
        let rows_mass = self.label_rows(cx, ids!(body_mass), content_w, self.insets[1]);
        let rows_note = if note_vis {
            self.label_rows(cx, ids!(mass_note), content_w, self.insets[2])
        } else {
            0
        };
        let rows_state = self.label_rows(cx, ids!(build_state), state_slot_w, self.insets[3]);

        let raw_extra_measure = rows_measure.saturating_sub(2);
        let raw_extra_mass = rows_mass.saturating_sub(1);
        let raw_extra_note = rows_note.saturating_sub(2);
        let state_cap = if failed { 8 } else { 3 };
        let raw_extra_state = rows_state.saturating_sub(state_cap);

        let width_half_px = (content_w * 2.0).round() as i32;
        let mut hold = match self.hold {
            Some(h) if h.item == self.item && h.width_half_px == width_half_px => h,
            _ => Hold {
                item: self.item,
                width_half_px,
                extra: [0; 4],
                extra_total: 0,
            },
        };

        let extra_measure = if failed {
            0
        } else {
            raw_extra_measure.max(hold.extra[0])
        };
        let extra_mass = raw_extra_mass.max(hold.extra[1]);
        let extra_note = if failed {
            0
        } else {
            raw_extra_note.max(hold.extra[2])
        };
        let extra_state = if failed {
            let needed = hold.extra_total.saturating_sub(extra_mass);
            raw_extra_state.max(needed)
        } else {
            let e = raw_extra_state.max(hold.extra[3]);
            let total = extra_measure + extra_mass + extra_note + e;
            if total < hold.extra_total {
                e + (hold.extra_total - total)
            } else {
                e
            }
        };

        if !failed {
            hold.extra[0] = extra_measure;
            hold.extra[2] = extra_note;
            hold.extra[3] = extra_state;
        }
        hold.extra[1] = extra_mass;
        hold.extra_total = hold
            .extra_total
            .max(extra_measure + extra_mass + extra_note + extra_state);
        self.hold = Some(hold);

        if let Some(mut slot) = self.view.view(cx, ids!(size_note_slot)).borrow_mut() {
            slot.walk.height = Size::Fixed(BASE_SIZE_H + extra_measure as f64 * step);
        }
        if let Some(mut mass) = self.view.label(cx, ids!(body_mass)).borrow_mut() {
            mass.walk.height = Size::Fixed(BASE_MASS_H + extra_mass as f64 * step);
        }
        if let Some(mut slot) = self.view.view(cx, ids!(mass_note_slot)).borrow_mut() {
            slot.walk.height = Size::Fixed(BASE_NOTE_H + extra_note as f64 * step);
        }
        let state_base = if failed {
            BASE_STATE_FAILED_H
        } else {
            BASE_STATE_H
        };
        if let Some(mut row) = self.view.view(cx, ids!(build_state_row)).borrow_mut() {
            row.walk.height = Size::Fixed(state_base + extra_state as f64 * step);
        }

        while self.view.draw_walk(cx, scope, walk).step().is_some() {}

        let mut need_redraw = false;
        if rebuild_vis {
            let actual_rb = self.view.widget(cx, ids!(rebuild)).area().rect(cx).size.x;
            if actual_rb > 0.0 {
                self.rebuild_width = actual_rb;
                if (actual_rb - used_rb).abs() > 0.5 {
                    need_redraw = true;
                }
            }
        }
        let actual_state_slot_w = if rebuild_vis && self.rebuild_width > 0.0 {
            (content_w - self.rebuild_width - REBUILD_SPACING).max(1.0)
        } else {
            state_slot_w
        };
        for (i, (vis, path, slot_w)) in [
            (measure_vis, ids!(measure), content_w),
            (true, ids!(body_mass), content_w),
            (note_vis, ids!(mass_note), content_w),
            (true, ids!(build_state), actual_state_slot_w),
        ]
        .into_iter()
        .enumerate()
        {
            if !vis {
                continue;
            }
            let actual_w = self.view.label(cx, path).area().rect(cx).size.x;
            if actual_w > 0.0 {
                let inset = (slot_w - actual_w).max(0.0);
                if (inset - self.insets[i]).abs() > 0.5 {
                    self.insets[i] = inset;
                    need_redraw = true;
                }
            }
        }
        if need_redraw {
            self.view.redraw(cx);
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}
