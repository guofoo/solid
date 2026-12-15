//! solid-viewport: the 3D view.
//!
//! A Makepad widget that shows bodies, lets the user look around, and reports picks and handle
//! drags. It knows nothing of documents or modeling: the app gives it meshes and placements.

pub use makepad_widgets;

pub mod camera;
pub mod math;
pub mod view;

pub use camera::StandardView;
pub use view::{
    Display, LabelLook, MeshData, Part, SceneBody, SceneLabel, SceneSketch, Section, SketchLook,
    SketchPlane, Snap, SolidViewport, SolidViewportRef, SolidViewportWidgetRefExt, Taps, Tool, ViewportAction,
};

use makepad_widgets::*;

/// Registers the view's shaders and widget. Call after `makepad_widgets::script_mod`.
pub fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    view::script_mod(vm)
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
