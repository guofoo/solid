//! The ground of the bar's status, drawn on an overlay of its own over the body of the window
//! (N-272): a status of more lines than one grows upward over the bottom of the view and is
//! painted over it, while the view keeps its rectangle. The ground handles no pointer event, so
//! the view under it answers the pointer as if it were not there.

use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.StatusGroundBase = #(StatusGround::register_widget(vm))
    mod.widgets.StatusGround = set_type_default() do mod.widgets.StatusGroundBase{
        width: Fill height: Fit
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct StatusGround {
    #[deref]
    pub view: View,
    #[rust]
    overlay: Option<DrawList2d>,
}

impl Widget for StatusGround {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        // Under the plain overlays, as a pane of glass is: a menu or a tooltip still paints over it.
        let open = !cx.is_drawing_overlay();
        if open {
            self.overlay.get_or_insert_with(|| DrawList2d::new(cx)).begin_overlay_under(cx);
        }
        while self.view.draw_walk(cx, scope, walk).step().is_some() {}
        if open {
            if let Some(list) = self.overlay.as_mut() { list.end(cx); }
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}
