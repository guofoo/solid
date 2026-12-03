//! Measurements for the opt-in hidden-window probe. Only the measured update
//! arms the observer. The driver lets preceding inputs settle before Return.
use super::*;
use makepad_widgets::makepad_draw::makepad_platform::frame_trace::presented_frames;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

thread_local! { static PENDING: Cell<bool> = const { Cell::new(false) }; }

pub fn dimension() {
    if solid_engine::sketch_trace::enabled() {
        solid_engine::sketch_trace::mark("dimension");
        arm_frame();
    }
}

pub(super) fn arm_frame() { PENDING.set(true); }

pub(super) fn take_frame_request() -> bool { PENDING.replace(false) }

impl App {
    pub(super) fn trace_sketch_frame(&self, cx: &Cx) {
        if let Some(dimensions::Drag::Point(d)) =
            self.s.editor.as_ref().and_then(|e| e.drag.as_ref())
        {
            if let Some((_, [x, y])) = d.preview.points.iter().find(|(id, _)| *id == d.point) {
                eprintln!(
                    "[sketch-drag-frame] {x} {y} {} {}",
                    d.target[0], d.target[1]
                );
            }
        }
        if !take_frame_request() {
            return;
        }
        if let Some((_, at)) = self
            .s
            .editor
            .as_ref()
            .and_then(|e| features::sketch(&self.s.doc, e.id))
            .and_then(|s| s.points.first())
        {
            if let Some([x, y]) = self
                .ui
                .solid_viewport(cx, ids!(viewport))
                .project_sketch_point(*at)
            {
                eprintln!("[sketch-anchor] {x} {y}");
            }
        }
        let before = presented_frames();
        std::thread::spawn(move || {
            let start = Instant::now();
            let deadline = std::env::var("SOLID_TEST_HANG_SECONDS").ok()
                .and_then(|s| s.parse().ok()).map(Duration::from_secs).unwrap_or(Duration::from_secs(3));
            while presented_frames() == before {
                if start.elapsed() > deadline {
                    return;
                }
                std::thread::sleep(Duration::from_micros(100));
            }
            solid_engine::sketch_trace::mark("present");
        });
    }
}
