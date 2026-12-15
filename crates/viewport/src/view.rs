//! The 3D view widget.
//!
//! The scene is drawn into a pass of its own (colour and depth textures) and shown on a quad, as
//! Makepad's `examples/hello_3d` does. The app gives the widget bodies to show ([`SceneBody`]) and
//! the selection; the widget reports clicks and drags as [`ViewportAction`]s and never changes the
//! document itself.
//!
//! Pointer: click picks a body (Shift adds). Dragging empty space orbits; Shift-drag, the right
//! button or the middle button with Shift pans; the wheel zooms. With the Move tool the selection
//! shows three arrows (drag one to move along it) and dragging a selected body slides it over the
//! ground. With the Rotate tool it shows three rings. In sketch mode the pointer maps to plane
//! coordinates and navigation stays available.

mod labels;
pub use labels::{LabelLook, SceneLabel};
mod section;
pub use section::{Display, Section};
mod replacement;
pub use replacement::PreparedBody;
mod parts;
mod picking;
pub use parts::{Part, PartHit};
use parts::PartOverlay;
use picking::SurfaceHit;
mod sketch;
pub use sketch::{SceneSketch, SketchLook, SketchPlane, SketchProjection, Snap};
use sketch::{DragPoint, SketchMode, ShownSketch};

mod camera;
use camera::{window_ray, window_xy};
mod drag;
pub use drag::{Taps, Tool};
use drag::PlatformTaps;
use drag::{Drag, Handle, HandleLayer, HANDLE_DEPTH_SCALE, HANDLE_LAYERS, HANDLE_REACH};
mod draw;
use draw::{
    arrow_matrix, face_buffers, line_buffers, line_geometry, upload_buffers, Buffers, AXIS_COLORS, OUTLINE_DEPTH,
};
macro_rules! viewport_semantics {
    () => {
        /// One node for the whole view, so that scripts and assistive tools find its rectangle.
        fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
            node.role = a11y_tree::Role::Canvas;
            makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "3D view");
        }
    };
}

mod events;
pub use events::ViewportAction;
mod reference;
mod scene;
pub use scene::{MeshData, SceneBody};
use scene::Shown;
mod script;
mod selection;
pub use selection::selection_pivot;
use selection::BodyStyle;
mod state;
use state::State;

use crate::camera::{OrbitCamera, StandardView};
use crate::math::*;
use makepad_widgets::*;
use std::sync::Arc;

include!("view/shaders.rs");

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawSolidBody {
    #[deref]
    draw_vars: DrawVars,
    #[live]
    model: Mat4f,
    #[live]
    color: Vec4f,
    #[live]
    tint: Vec4f,
    #[live]
    tune: Vec4f,
    #[live]
    clip_plane: Vec4f,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawSolidEdge {
    #[deref]
    draw_vars: DrawVars,
    #[live]
    model: Mat4f,
    #[live]
    color: Vec4f,
    #[live]
    params: Vec4f,
    #[live(1.0)]
    depth_factor: f32,
    #[live]
    dash_period: f32,
    #[live]
    fringe: f32,
    #[live]
    clip_plane: Vec4f,
}

#[derive(Script, Widget)]
pub struct SolidViewport {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[redraw]
    #[rust]
    area: Area,
    #[live]
    draw_body: DrawSolidBody,
    #[live]
    draw_edge: DrawSolidEdge,
    #[live]
    draw_grid: DrawSolidEdge,
    #[live]
    draw_fill: DrawSolidEdge,
    #[live]
    draw_image: DrawQuad,
    #[live]
    draw_plate: DrawColor,
    #[live]
    draw_label: DrawText,
    #[new]
    pass: DrawPass,
    #[new]
    draw_list: DrawList,
    #[new]
    color_texture: Texture,
    #[new]
    depth_texture: Texture,
    #[rust]
    state: State,
}

impl SolidViewport {
    fn draw_scene(&mut self, cx: &mut Cx2d, dpi: f64) {
        let s = &self.state;
        let (w, h) = ((s.rect.size.x * dpi) as f32, (s.rect.size.y * dpi) as f32);
        let px = dpi as f32;

        self.draw_edge.depth_factor = OUTLINE_DEPTH;
        self.draw_grid.depth_factor = 1.0;
        self.draw_fill.params.y = 1.;
        // Bodies, each followed by its outline.
        for shown in &s.shown {
            let style = s.body_style(shown.body.id);
            let draw = s.body_draw(&shown.body, &style);
            let model = s.camera.model_matrix(&shown.body.matrix);
            let plane = s.clip_uniform(shown.body.id);
            let section = s.sections.get(&shown.body.id);
            if draw.fill {
                let c = shown.body.color.map(|v| v as f32 / 255.0);
                self.draw_body.model = model;
                self.draw_body.color = vec4(c[0], c[1], c[2], 1.0);
                self.draw_body.tint = style.tint;
                self.draw_body.tune = vec4(1.0, 0.0, 0.0, 0.0);
                self.draw_body.clip_plane = plane;
                self.draw_body.draw(cx, &shown.render.faces);
                if let Some(cap) = section.and_then(|s| s.geometry.as_ref()) {
                    self.draw_body.color = draw.cap;
                    self.draw_body.tune.y = 1.0;
                    self.draw_body.clip_plane = Vec4f::default();
                    self.draw_body.draw(cx, cap);
                }
            }
            if draw.silhouette {
                self.draw_body.model = model;
                self.draw_body.color = draw.edge;
                self.draw_body.tint = vec4(0.0, 0.0, 0.0, 0.0);
                self.draw_body.tune = vec4(1.0, 0.0, 1.0, 0.0);
                self.draw_body.clip_plane = plane;
                self.draw_body.draw(cx, &shown.render.faces);
            }
            if draw.outlines {
                self.draw_edge.model = model;
                self.draw_edge.color = draw.edge;
                self.draw_edge.params = vec4(style.width * px, 1., w, h);
                self.draw_edge.clip_plane = plane;
                self.draw_edge.draw(cx, &shown.render.edges);
                // The cut's outline lies on the plane: it is not clipped by it.
                if let Some(outline) = section.and_then(|s| s.outline.as_ref()) {
                    self.draw_edge.clip_plane = Vec4f::default();
                    self.draw_edge.draw(cx, outline);
                }
            }
        }

        // All opaque bodies and their outlines have populated the depth buffer.
        self.draw_parts(cx, px, w, h);
        // The same shaders also draw unsectioned sketches and handles.
        self.draw_edge.clip_plane = Vec4f::default();
        self.draw_fill.clip_plane = Vec4f::default();
        self.draw_body.clip_plane = Vec4f::default();
        let s = &self.state;
        // The ground: grid and axes, see-through, after the bodies so that they blend over them.
        let grid_matrix = s.sketch.as_ref().map_or(IDENTITY, |mode| mode.plane.grid_matrix());
        self.draw_grid.model = s.camera.model_matrix(&grid_matrix);
        self.draw_grid.fringe = 1.0;
        self.draw_grid.params = vec4(px, 1.0, w, h);
        if let Some(g) = &s.grid_minor {
            self.draw_grid.color = vec4(0.25, 0.30, 0.38, 0.10);
            self.draw_grid.draw(cx, g);
        }
        if let Some(g) = &s.grid_major {
            self.draw_grid.color = vec4(0.25, 0.30, 0.38, 0.22);
            self.draw_grid.draw(cx, g);
        }
        let forward = s.camera.basis().2;
        for &(line, color) in sketch::grid_axes(s.sketch.is_some()) {
            // A world axis seen end-on (the Y axis from Top) carries nothing, and in perspective
            // it would be drawn as a slanted line running from the origin to the edge of the view.
            if s.sketch.is_none() && forward[line].abs() > 0.995 {
                continue;
            }
            if let Some(g) = &s.axis_lines[line] {
                let c = AXIS_COLORS[color];
                self.draw_grid.color = vec4(c[0], c[1], c[2], 0.75);
                self.draw_grid.params = vec4(1.4 * px, 1.0, w, h);
                self.draw_grid.draw(cx, g);
            }
        }

        // Draw all transparent interiors before the outlines.
        self.draw_fill.params.y = 0.999;
        for shown in &s.sketches {
            let (color, _, alpha) = shown.sketch.look.style();
            if let Some(fill) = shown.fill.as_ref().filter(|_| alpha > 0.0) {
                self.draw_fill.depth_factor = shown.sketch.look.depth_factor(s.sketch.is_some());
                self.draw_fill.model = s.camera.model_matrix(&shown.sketch.matrix);
                self.draw_fill.color = vec4(color.x, color.y, color.z, alpha);
                self.draw_fill.draw(cx, fill);
            }
        }
        for shown in &s.sketches {
            if let Some(lines) = &shown.lines {
                let (color, width, _) = shown.sketch.look.style();
                self.draw_edge.depth_factor = shown.sketch.look.depth_factor(s.sketch.is_some());
                self.draw_edge.model = s.camera.model_matrix(&shown.sketch.matrix);
                self.draw_edge.color = color;
                self.draw_edge.dash_period = shown.sketch.look.dash_period() * px;
                let depth = if matches!(shown.sketch.look, SketchLook::ReferencePlane | SketchLook::PickedPlane) {
                    1.0
                } else { sketch::OUTLINE_EYE_SCALE };
                self.draw_edge.params = vec4(width * px, depth, w, h);
                self.draw_edge.draw(cx, lines);
            }
        }
        self.draw_edge.dash_period = 0.0;
        if let Some(square) = &s.point_square {
            // Match the outline's near clipping and pull the squares just in front in clip depth.
            self.draw_fill.params.y = sketch::OUTLINE_EYE_SCALE;
            for shown in s.sketches.iter().filter(|s| !s.sketch.points.is_empty()) {
                self.draw_fill.color = shown.sketch.look.style().0;
                self.draw_fill.depth_factor = shown.sketch.look.depth_factor(s.sketch.is_some()) * 0.995;
                for matrix in s.point_squares(&shown.sketch) {
                    self.draw_fill.model = s.camera.model_matrix(&matrix);
                    self.draw_fill.draw(cx, square);
                }
            }
        }
        if let Some(mode) = &s.sketch {
            if let (Some((abs, alt)), Some(mesh)) = (mode.pointer, &s.snap_cross) {
                if let Some(hit) = s.sketch_hit(abs, alt) {
                    self.draw_grid.depth_factor = 0.005;
                    self.draw_grid.model = s.camera.model_matrix(&s.cross_matrix(mode.plane.world(hit.point)));
                    self.draw_grid.fringe = 0.0;
                    self.draw_grid.params = vec4(2.0 * px, 0.996, w, h);
                    self.draw_grid.color = sketch::cross_color(hit.snap);
                    self.draw_grid.draw(cx, mesh);
                }
            }
            return;
        }

        for (index, layer) in HANDLE_LAYERS.into_iter().enumerate() {
            let depth_band = (HANDLE_LAYERS.len() - index) as f32;
            match layer {
                HandleLayer::Section => self.draw_section_handle(cx, depth_band),
                HandleLayer::Object => self.draw_object_handles(cx, depth_band),
            }
        }
    }
}
