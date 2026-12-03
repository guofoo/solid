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
mod sketch;
pub use sketch::{SceneSketch, SketchLook, SketchPlane, SketchProjection, Snap};
use sketch::{DragPoint, SketchMode, ShownSketch};

use crate::camera::{OrbitCamera, StandardView};
use crate::math::*;
use makepad_widgets::*;
use std::sync::Arc;

fn window_ray(camera: &OrbitCamera, rect: Rect, aspect: f64, abs: Vec2d) -> (V3, V3) {
    let nx = (abs.x - rect.pos.x) / rect.size.x.max(1.0) * 2.0 - 1.0;
    let ny = 1.0 - (abs.y - rect.pos.y) / rect.size.y.max(1.0) * 2.0;
    camera.ray(nx, ny, aspect)
}

fn window_xy(rect: Rect, ndc: [f64; 2]) -> [f64; 2] {
    [rect.pos.x + (ndc[0] * 0.5 + 0.5) * rect.size.x, rect.pos.y + (0.5 - ndc[1] * 0.5) * rect.size.y]
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.math.*
    use mod.shader.*
    use mod.draw
    use mod.geom

    // Shaded faces. `tune.x` scales the vertex towards the eye: 1 leaves it, a little less than 1
    // lets something win the depth test without moving on screen, a small value puts it in front
    // of everything (the handles). A positive tune.y draws an unlit cap. `tint` mixes by its alpha.
    mod.draw.DrawSolidBody = mod.std.set_type_default() do #(DrawSolidBody::script_shader(vm)){
        alpha_blend: false
        cull_mode: @Back
        vertex_pos: vertex_position(vec4f)
        fb0: fragment_output(0, vec4f)
        draw_call: uniform_buffer(draw.DrawCallUniforms)
        draw_pass: uniform_buffer(draw.DrawPassUniforms)
        draw_list: uniform_buffer(draw.DrawListUniforms)
        geom: vertex_buffer(geom.IcoVertex, geom.IcoGeom)
        v_section: varying(float)
        v_normal: varying(vec3f)
        v_view: varying(vec3f)

        vertex: fn() {
            self.v_section = dot(self.clip_plane, vec4(self.geom.pos.xyz, 1.0))
            let world = self.model * vec4(self.geom.pos.x, self.geom.pos.y, self.geom.pos.z, 1.0)
            let world_normal = self.model * vec4(self.geom.normal.x, self.geom.normal.y, self.geom.normal.z, 0.0)
            let view_normal = self.draw_pass.camera_view * vec4(world_normal.x, world_normal.y, world_normal.z, 0.0)
            self.v_normal = view_normal.xyz
            let view_pos = self.draw_pass.camera_view * world
            self.v_view = view_pos.xyz
            let s = self.tune.x
            let parallel = (self.draw_pass.camera_projection * vec4(0.0, 0.0, 0.0, 1.0)).w
            let xy_scale = s + (1.0 - s) * parallel
            let clip = self.draw_pass.camera_projection * vec4(view_pos.xy * xy_scale, view_pos.z * s, 1.0)
            self.vertex_pos = clip
            if self.tune.w > 0.0 {
                self.vertex_pos = vec4(clip.xy, (clip.z + self.tune.w * clip.w) * 0.001, clip.w)
            }
        }

        pixel: fn() {
            let n = normalize(self.v_normal)
            // A positive tune.z draws only the outline of curved faces (wireframe): where the
            // surface turns away from the eye, a band a few pixels wide whatever the zoom (the
            // facing's change per pixel sets it). A flat face, whose normal does not change, never
            // qualifies, not even seen edge on.
            let parallel = (self.draw_pass.camera_projection * vec4(0.0, 0.0, 0.0, 1.0)).w
            let sight = if parallel > 0.0 { vec3(0.0, 0.0, 1.0) } else { normalize(vec3(0.0, 0.0, 0.0) - self.v_view) }
            let facing = dot(n, sight)
            let slope = length(vec2(dFdx(facing), dFdy(facing)))
            let bend = length(dFdx(n)) + length(dFdy(n))
            if self.v_section > 0.0 { discard() }
            if self.tune.z > 0.0 {
                if bend < 0.0001 || abs(facing) > slope * 3.0 { discard() }
                return self.color
            }
            if self.tune.y > 0.0 { return self.color }
            // Lit from the viewer's upper left, with a weaker fill from the right, in view space:
            // the model looks the same from every side.
            let key = max(dot(n, normalize(vec3(-0.35, 0.55, 0.75))), 0.0)
            let fill = max(dot(n, normalize(vec3(0.65, -0.15, 0.45))), 0.0)
            let lit = 0.52 + key * 0.46 + fill * 0.12
            let base = self.color.xyz * lit
            let rgb = base * (1.0 - self.tint.w) + self.tint.xyz * self.tint.w
            return vec4(rgb, 1.0)
        }

        fragment: fn() {
            self.fb0 = self.pixel()
        }
    }

    // Lines of a constant width on screen. Each segment is a quad of four vertices that carry both
    // end points (in `pos.xyz` and `normal.xyz`), the side of the line they are on (`pos.w`) and
    // which end they sit at (`normal.w`). `params` is (width in pixels, eye scale, view width in
    // pixels, view height in pixels).
    mod.draw.DrawSolidEdge = mod.std.set_type_default() do #(DrawSolidEdge::script_shader(vm)){
        alpha_blend: true
        cull_mode: @None
        vertex_pos: vertex_position(vec4f)
        fb0: fragment_output(0, vec4f)
        draw_call: uniform_buffer(draw.DrawCallUniforms)
        draw_pass: uniform_buffer(draw.DrawPassUniforms)
        draw_list: uniform_buffer(draw.DrawListUniforms)
        geom: vertex_buffer(geom.IcoVertex, geom.IcoGeom)

        v_section: varying(float)
        v_dash: varying(float)
        v_across: varying(vec2f)

        vertex: fn() {
            let s = self.params.y
            let wa = self.model * vec4(self.geom.pos.x, self.geom.pos.y, self.geom.pos.z, 1.0)
            let wb = self.model * vec4(self.geom.normal.x, self.geom.normal.y, self.geom.normal.z, 1.0)
            let mut da = dot(self.clip_plane, vec4(self.geom.pos.xyz, 1.0))
            let mut db = dot(self.clip_plane, vec4(self.geom.normal.xyz, 1.0))
            let va = self.draw_pass.camera_view * wa
            let vb = self.draw_pass.camera_view * wb
            let parallel = (self.draw_pass.camera_projection * vec4(0.0, 0.0, 0.0, 1.0)).w
            let xy_scale = s + (1.0 - s) * parallel
            let mut ca = self.draw_pass.camera_projection * vec4(va.xy * xy_scale, va.z * s, 1.0)
            let mut cb = self.draw_pass.camera_projection * vec4(vb.xy * xy_scale, vb.z * s, 1.0)
            // An end behind the eye has no place on screen: cut the segment where it comes in
            // front of the eye first (any w > 0 projects onto the same screen line; the near
            // plane then clips the rest). Without this a long line through the eye, such as an
            // axis seen end-on, became a wide wedge.
            let w_min = 0.0005 * max(ca.w, cb.w)
            if ca.w < w_min && cb.w >= w_min {
                let t = (w_min - ca.w) / (cb.w - ca.w)
                da = da + (db - da) * t
                ca = ca + (cb - ca) * t
            }
            if cb.w < w_min && ca.w >= w_min {
                let t = (w_min - cb.w) / (ca.w - cb.w)
                db = db + (da - db) * t
                cb = cb + (ca - cb) * t
            }
            let ka = max(ca.w, 0.00001)
            let kb = max(cb.w, 0.00001)
            let dx = (cb.x / kb - ca.x / ka) * self.params.z
            let dy = (cb.y / kb - ca.y / ka) * self.params.w
            let len = max(sqrt(dx * dx + dy * dy), 0.000001)
            let side = self.geom.pos.w
            let end = self.geom.normal.w
            self.v_section = da + (db - da) * end
            let here = ca + (cb - ca) * end
            let kh = max(here.w, 0.00001)
            // Anchor the pattern in screen space so short arc facets share the dash phase.
            if self.dash_period > 0.0 {
                let horizontal = abs(dx) > abs(dy)
                let a = if horizontal { ca.x / ka * self.params.z } else { ca.y / ka * self.params.w }
                let span = if horizontal { dx } else { dy }
                let start = a * 0.5 / self.dash_period
                let finish = (a + span) * 0.5 / self.dash_period
                self.v_dash = start + (finish - start) * end
                // A short leg can fit entirely in one gap. Keep a mark at its middle.
                if floor(start) == floor(finish) && min(fract(start), fract(finish)) > 0.68 {
                    self.v_dash = 0.84 + end
                }
            } else { self.v_dash = 0.0 }
            // The line's normal on screen, one pixel being 2 / size in clip space.
            let width = self.params.x + self.fringe
            // Divide the interpolated pair to recover a screen-linear pixel distance.
            self.v_across = vec2(side * width * 0.5 * kh, kh)
            let ox = 0.0 - dy / len * side * width / self.params.z * kh
            let oy = dx / len * side * width / self.params.w * kh
            self.vertex_pos = vec4(here.x + ox, here.y + oy, here.z * self.depth_factor, here.w)
        }

        pixel: fn() {
            if self.v_section > 0.0 { discard() }
            if self.dash_period > 0.0 && fract(self.v_dash) > 0.68 { discard() }
            let coverage = if self.fringe > 0.0 {
                clamp((self.params.x + 1.0) * 0.5 - abs(self.v_across.x / self.v_across.y), 0.0, 1.0)
            } else { 1.0 }
            let alpha = self.color.w * coverage
            return vec4(self.color.xyz * alpha, alpha)
        }

        fragment: fn() {
            self.fb0 = self.pixel()
        }
    }

    mod.widgets.SolidViewportBase = #(SolidViewport::register_widget(vm))
    mod.widgets.SolidViewport = set_type_default() do mod.widgets.SolidViewportBase{
        width: Fill
        height: Fill
        // The ground grid is see-through: it must not hide what is drawn behind it later.
        draw_grid +: {depth_write: false}
        // Flat, two-sided, premultiplied fill. Reuse the edge shader's colour and fragment stage.
        draw_fill +: {
            depth_write: false
            vertex: fn() {
                self.v_dash = 0.0
                self.v_across = vec2(0.0, 1.0)
                self.v_section = dot(self.clip_plane, vec4(self.geom.pos.xyz, 1.0))
                let world = self.model * vec4(self.geom.pos.x, self.geom.pos.y, self.geom.pos.z, 1.0)
                let pos = self.draw_pass.camera_view * world
                // Eye scale controls coplanar ordering without changing the screen position.
                let parallel = (self.draw_pass.camera_projection * vec4(0.0, 0.0, 0.0, 1.0)).w
                let s = self.params.y
                let xy_scale = s + (1.0 - s) * parallel
                let clip = self.draw_pass.camera_projection * vec4(pos.xy * xy_scale, pos.z * s, 1.0)
                self.vertex_pos = vec4(clip.xy, clip.z * self.depth_factor, clip.w)
            }
        }
        draw_label +: {
            ink_centered: true
            text_style: theme.font_regular{line_spacing: theme.font_wdgt_line_spacing}
        }
        draw_image +: {
            scene_texture: texture_2d(float)
            pixel: fn() {
                // The scene over a soft vertical gradient.
                let c = self.scene_texture.sample(self.pos)
                let top = vec3(0.985, 0.988, 0.992)
                let bottom = vec3(0.86, 0.885, 0.915)
                let bg = top + (bottom - top) * self.pos.y
                return vec4(bg * (1.0 - c.w) + c.xyz, 1.0)
            }
        }
    }
}

/// The triangles and sharp edges of one body, in its own frame (millimetres).
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub edges: Vec<[[f32; 3]; 2]>,
    /// Edge index per segment of `edges`. Empty for meshes without edge identities.
    pub edge_of: Vec<u32>,
    /// Face index per triangle of `indices`. Empty for meshes without face identities.
    pub face_of: Vec<u32>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// One body to show.
#[derive(Clone, Debug)]
pub struct SceneBody {
    pub id: u64,
    pub mesh: Arc<MeshData>,
    /// Where the mesh sits in the world.
    pub matrix: M34,
    pub color: [u8; 3],
}

/// What a drag in the view does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Move,
    Rotate,
}

/// What the view reports to the app.
#[derive(Clone, Debug, Default)]
pub enum ViewportAction {
    #[default]
    None,
    Inspect(PartHit),
    Context { at: Vec2d, body: Option<u64>, hit: Option<PartHit> },
    /// A click: the body under the pointer, or none. `additive` with Shift held.
    Pick { id: Option<u64>, additive: bool },
    /// The part under the press. Point and normal are in mesh coordinates.
    PickPart { body: u64, part: Part, point: [f64; 3], normal: [f64; 3], additive: bool },
    /// A surface without a part ID, such as a section cap. Point is in mesh coordinates.
    PickSurface { body: u64, point: [f64; 3], cap: Option<Section> },
    /// The face or edge a click would pick now, lit in the view while parts are picked; none
    /// when the pointer leaves it. Sent when it changes. Point and normal are in mesh coordinates.
    PartHover(Option<PartHit>),
    /// A hover in plane coordinates (mm). Reach is eight layout points measured in the plane.
    SketchHover { point: [f64; 2], snap: Snap, reach: f64 },
    /// A sketch Pick in layout points, including any label plate under the release.
    SketchPick { at: [f64; 2], label: Option<u64>, additive: bool, double: bool, projection: SketchProjection },
    /// A primary click with the same mapping as hover. Shift at press sets `additive`.
    SketchClick { point: [f64; 2], raw: [f64; 2], snap: Snap, reach: f64, additive: bool, double: bool },
    /// A label click, with unsnapped coordinates and pick reach when a sketch plane is under the pointer.
    LabelClick { id: u64, additive: bool, plane_hit: Option<([f64; 2], f64)> },
    /// Index in the snap-point list at press. Emitted when the drag crosses the click threshold.
    SketchDragBegin { index: usize },
    /// Current snapped plane coordinates, or the original point with `Snap::Free` on Escape.
    SketchDrag { point: [f64; 2], snap: Snap, reach: f64 },
    SketchDragEnd,
    /// A handle or body drag started. Every `MoveBy` and `RotateBy` until `DragEnd` is measured
    /// from the selection as it was at this moment.
    DragBegin,
    /// Move the selection by this much in all (millimetres).
    MoveBy { delta: [f64; 3] },
    /// Turn the selection by this much in all about the world axis `axis` (0 X, 1 Y, 2 Z).
    RotateBy { axis: usize, degrees: f64 },
    /// The section arrow was pressed. The app can remember its exact starting offset.
    SectionDragBegin,
    /// Incremental section offset along the visible section arrow, in millimetres.
    SectionMoved { by: f64 },
    Navigated(&'static str),
    DragEnd,
}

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

impl DrawSolidBody {
    fn draw(&mut self, cx: &mut CxDraw, mesh: &Geometry) {
        self.draw_vars.geometry_id = Some(mesh.geometry_id());
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&mut self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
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

impl DrawSolidEdge {
    fn draw(&mut self, cx: &mut CxDraw, mesh: &Geometry) {
        self.draw_vars.geometry_id = Some(mesh.geometry_id());
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&mut self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
}

/// A body as the view holds it: the app's description and its buffers on the GPU.
struct Shown {
    body: SceneBody,
    render: Arc<replacement::RenderMesh>,
}

/// The parts of a handle. Axes are 0 X, 1 Y, 2 Z.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Handle {
    Arrow(usize),
    Ring(usize),
    Section,
}

#[derive(Clone, Debug, Default)]
enum Drag {
    #[default]
    None,
    /// Pressed, not yet moved far enough to be a drag. `body` is what was under the pointer.
    Pressed { body: Option<u64>, handle: Option<Handle>, primary: bool, shift: bool, pan: bool },
    SketchPressed { primary: bool, shift: bool, pan: bool, candidate: Option<DragPoint> },
    SketchPoint { point: DragPoint, last_alt: bool },
    Orbit,
    Pan,
    /// Along a world axis through `pivot`: `start` is the parameter along it at the press.
    MoveAxis { axis: usize, pivot: V3, start: f64 },
    MoveSection { pivot: V3, normal: V3, last: Option<f64> },
    /// Over the horizontal plane through `anchor`, the point grabbed.
    MovePlane { anchor: V3 },
    /// About a world axis through `pivot`: `last` is the pointer's angle at the latest event and
    /// `turned` the sum of the steps since the press, radians.
    Rotate { axis: usize, pivot: V3, last: f64, turned: f64 },
}

#[derive(Default)]
struct State {
    camera: OrbitCamera,
    section: Option<Section>,
    section_center: Option<V3>,
    section_scene: Arc<[SceneBody]>,
    section_worker: Option<section::SectionWorker>,
    sections: std::collections::HashMap<u64, section::BodySection>,
    scene_wanted: Vec<SceneBody>,
    scene_reply: Option<replacement::SceneReply>,
    overlay_reply: Option<parts::OverlayReply>,
    render_cache: replacement::RenderCache,
    display: Display,
    sketch: Option<SketchMode>,
    sketches: Vec<ShownSketch>,
    labels: Vec<SceneLabel>,
    label_plates: Vec<(u64, Rect)>,
    relation_predecessors: std::collections::HashMap<u64, Option<u64>>,
    point_dragging: bool,
    projected_sketch_picking: bool,
    sketch_point_picking: bool,
    free_placement: bool,
    label_picking: bool,
    double_press: bool,
    last_click_body: Option<u64>,
    shown: Vec<Shown>,
    selection: Vec<u64>,
    marked: Vec<u64>,
    hover: Option<u64>,
    hover_handle: Option<Handle>,
    part_picking: bool,
    face_only_picking: bool,
    hover_part: Option<(u64, Part)>,
    hover_hit: Option<PartHit>,
    pressed_part: Option<PartHit>,
    surface_picking: bool,
    picked_parts: Vec<(u64, Part)>,
    overlays: Vec<PartOverlay>,
    overlays_dirty: bool,
    hover_pointer: Option<Vec2d>,
    refresh_hover: bool,
    tool: Tool,
    drag: Drag,
    last_abs: Vec2d,
    rect: Rect,
    grid_minor: Option<Geometry>,
    grid_major: Option<Geometry>,
    axis_lines: [Option<Geometry>; 3],
    arrow: Option<Geometry>,
    ring: Option<Geometry>,
    added: std::collections::HashSet<u64>,
    fit_pending: bool,
    fit_sketch_on_layout: bool,
    point_square: Option<Geometry>,
    snap_cross: Option<Geometry>,
}

#[derive(Clone, Copy)]
struct SurfaceHit<'a> {
    body: &'a SceneBody,
    /// Original mesh triangle, or None for the section cap.
    triangle: Option<usize>,
    distance: f64,
}

struct BodyStyle {
    tint: Vec4f,
    edge: Vec4f,
    width: f32,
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

const AXIS_COLORS: [[f32; 3]; 3] = [[0.86, 0.22, 0.20], [0.22, 0.66, 0.26], [0.20, 0.42, 0.90]];
const SELECT_COLOR: [f32; 3] = [0.16, 0.47, 0.96];
const HANDLE_DEPTH_SCALE: f32 = 0.06;

#[derive(Clone, Copy)]
enum HandleLayer { Section, Object }
const HANDLE_LAYERS: [HandleLayer; 2] = [HandleLayer::Section, HandleLayer::Object];
/// A handle's length as a share of the view's height.
const HANDLE_SIZE: f64 = 0.17;
/// How near the pointer must be to a handle to grab it, layout points.
const HANDLE_REACH: f64 = 9.0;
/// A press becomes a drag after this many layout points.
const DRAG_START: f64 = 4.0;
// Coplanar outlines precede their face by a few depth-buffer rounding units.
// Changing the world-space distance to the eye would expose covered edges.
const OUTLINE_DEPTH: f32 = 1.0 - 2.0 * f32::EPSILON;

const MOVE_SNAP: f64 = 1.0;
const ROTATE_SNAP: f64 = 5.0;

impl ScriptHook for SolidViewport {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        vm.with_cx_mut(|cx| {
            self.color_texture = Texture::new_with_format(
                cx,
                TextureFormat::RenderBGRAu8 { size: TextureSize::Auto, initial: true },
            );
            self.depth_texture = Texture::new_with_format(
                cx,
                TextureFormat::DepthD32 { size: TextureSize::Auto, initial: true },
            );
            // Cleared to nothing: the quad that shows the scene lays it over the background.
            self.pass.set_color_texture(cx, &self.color_texture, DrawPassClearColor::ClearWith(vec4(0.0, 0.0, 0.0, 0.0)));
            self.pass.set_depth_texture(cx, &self.depth_texture, DrawPassClearDepth::ClearWith(1.0));
            self.pass.set_keep_camera_matrix(cx, true);

            let s = &mut self.state;
            s.grid_minor = Some(line_geometry(cx, &grid_lines(10.0, 300.0, false)));
            s.grid_major = Some(line_geometry(cx, &grid_lines(50.0, 300.0, true)));
            for i in 0..3 {
                let mut far = [0.0f32; 3];
                far[i] = 300.0;
                let mut near = [0.0f32; 3];
                near[i] = if i == 1 { 0.0 } else { -300.0 };
                s.axis_lines[i] = Some(line_geometry(cx, &[[near, far]]));
            }
            s.point_square = Some(sketch::fill_geometry(cx, [
                [-0.5, -0.5, 0.], [0.5, -0.5, 0.], [0.5, 0.5, 0.], [-0.5, 0.5, 0.],
            ].into_iter(), vec![0, 1, 2, 0, 2, 3]));
            s.snap_cross = Some(line_geometry(cx, &[
                [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
                [[0.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            ]));
            s.arrow = Some(face_geometry(cx, &arrow_mesh()));
            s.ring = Some(face_geometry(cx, &ring_mesh()));
        });
    }
}

// Geometry.

/// The buffers of a body's faces: position (w = 1) and normal (w = 0) per vertex.
fn face_geometry(cx: &mut Cx, mesh: &MeshData) -> Geometry {
    upload_buffers(cx, face_buffers(mesh))
}

type Buffers = (Vec<u32>, Vec<f32>);

fn face_buffers(mesh: &MeshData) -> Buffers {
    let mut vertices = Vec::with_capacity(mesh.positions.len() * 8);
    for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
        vertices.extend_from_slice(&[p[0], p[1], p[2], 1.0, n[0], n[1], n[2], 0.0]);
    }
    (mesh.indices.clone(), vertices)
}

fn upload_buffers(cx: &mut Cx, (indices, vertices): Buffers) -> Geometry {
    let geometry = Geometry::new(cx);
    geometry.update(cx, indices, vertices);
    geometry
}

/// The buffers of line segments: a quad per segment, see the edge shader.
fn line_geometry(cx: &mut Cx, segments: &[[[f32; 3]; 2]]) -> Geometry {
    let (indices, vertices) = line_buffers(segments);
    let geometry = Geometry::new(cx);
    geometry.update(cx, indices, vertices);
    geometry
}

fn line_buffers(segments: &[[[f32; 3]; 2]]) -> (Vec<u32>, Vec<f32>) {
    let mut vertices = Vec::with_capacity(segments.len() * 32);
    let mut indices = Vec::with_capacity(segments.len() * 6);
    for [a, b] in segments {
        let first = (vertices.len() / 8) as u32;
        for (side, end) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
            vertices.extend_from_slice(&[a[0], a[1], a[2], side, b[0], b[1], b[2], end]);
        }
        indices.extend_from_slice(&[first, first + 1, first + 2, first + 2, first + 1, first + 3]);
    }
    (indices, vertices)
}

/// The ground grid's lines every `step` out to `extent`. The lines through the origin are left to
/// the coloured axes, and a minor grid leaves out the lines the major grid draws.
fn grid_lines(step: f32, extent: f32, major: bool) -> Vec<[[f32; 3]; 2]> {
    let mut lines = Vec::new();
    let n = (extent / step).round() as i32;
    for i in -n..=n {
        if i == 0 || (!major && i % 5 == 0) {
            continue;
        }
        let t = i as f32 * step;
        lines.push([[t, 0.0, -extent], [t, 0.0, extent]]);
        lines.push([[-extent, 0.0, t], [extent, 0.0, t]]);
    }
    lines
}

/// A ring of points round the Y axis.
fn circle(radius: f32, y: f32, n: usize) -> Vec<[f32; 3]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [radius * a.cos(), y, radius * a.sin()]
        })
        .collect()
}

/// An arrow of length 1 along +Y from the origin: a thin shaft and a cone tip.
fn arrow_mesh() -> MeshData {
    let n = 16;
    let mut m = MeshData::default();
    let shaft = 0.014;
    let (tip_from, tip_radius) = (0.78, 0.05);
    // The shaft: two rings joined by quads, normals pointing outward.
    let (lo, hi) = (circle(shaft, 0.0, n), circle(shaft, tip_from, n));
    for i in 0..n {
        let normal = [lo[i][0] / shaft, 0.0, lo[i][2] / shaft];
        m.positions.push(lo[i]);
        m.normals.push(normal);
        m.positions.push(hi[i]);
        m.normals.push(normal);
    }
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        let (a, b, c, d) = (i * 2, i * 2 + 1, j * 2, j * 2 + 1);
        // Both windings, as for the ring: a handle is seen from every side.
        m.indices.extend_from_slice(&[a, b, c, c, b, d, a, c, b, c, d, b]);
    }
    // The tip: a fan from the apex to a ring.
    let base = circle(tip_radius, tip_from, n);
    let first = m.positions.len() as u32;
    for p in &base {
        m.positions.push(*p);
        m.normals.push([p[0] / tip_radius, 0.25, p[2] / tip_radius]);
    }
    let apex = m.positions.len() as u32;
    m.positions.push([0.0, 1.0, 0.0]);
    m.normals.push([0.0, 1.0, 0.0]);
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        m.indices.extend_from_slice(&[first + i, apex, first + j, first + i, first + j, apex]);
    }
    m
}

/// A thin ring of radius 1 round the Y axis.
fn ring_mesh() -> MeshData {
    let (segments, sides, tube) = (72usize, 8usize, 0.012f32);
    let mut m = MeshData::default();
    for i in 0..segments {
        let a = i as f32 / segments as f32 * std::f32::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        for j in 0..sides {
            let b = j as f32 / sides as f32 * std::f32::consts::TAU;
            let (cb, sb) = (b.cos(), b.sin());
            m.positions.push([(1.0 + tube * cb) * ca, tube * sb, (1.0 + tube * cb) * sa]);
            m.normals.push([cb * ca, sb, cb * sa]);
        }
    }
    let (segments, sides) = (segments as u32, sides as u32);
    for i in 0..segments {
        let i2 = (i + 1) % segments;
        for j in 0..sides {
            let j2 = (j + 1) % sides;
            let (a, b, c, d) = (i * sides + j, i2 * sides + j, i * sides + j2, i2 * sides + j2);
            // Both windings: the ring is seen from every side and is too thin to tell.
            m.indices.extend_from_slice(&[a, c, b, b, c, d, a, b, c, b, d, c]);
        }
    }
    m
}

fn to_mat4(m: &M34) -> Mat4f {
    Mat4f {
        v: [
            m[0][0] as f32, m[1][0] as f32, m[2][0] as f32, 0.0,
            m[0][1] as f32, m[1][1] as f32, m[2][1] as f32, 0.0,
            m[0][2] as f32, m[1][2] as f32, m[2][2] as f32, 0.0,
            m[0][3] as f32, m[1][3] as f32, m[2][3] as f32, 1.0,
        ],
    }
}

impl OrbitCamera {
    /// The GPU world origin is the orbit target. Subtract it in document
    /// precision, while each vertex is still in the object's local frame.
    fn model_matrix(&self, matrix: &M34) -> Mat4f {
        let mut relative = *matrix;
        for (row, target) in relative.iter_mut().zip(self.target) {
            row[3] -= target;
        }
        to_mat4(&relative)
    }

    fn view_matrix(&self) -> Mat4f {
        let (right, up, forward) = self.basis();
        to_mat4(&[
            [right[0], right[1], right[2], 0.],
            [up[0], up[1], up[2], 0.],
            [-forward[0], -forward[1], -forward[2], -self.distance],
        ])
    }
}

/// The matrix that puts a unit handle (drawn along or round +Y) at `pivot`, turned to `axis` and
/// scaled to `size`.
fn handle_matrix(axis: usize, pivot: V3, size: f64) -> M34 {
    arrow_matrix(crate::math::axis(axis), pivot, size)
}

fn arrow_matrix(y: V3, pivot: V3, size: f64) -> M34 {
    let (z, x) = plane_basis(y);
    [
        [x[0] * size, y[0] * size, z[0] * size, pivot[0]],
        [x[1] * size, y[1] * size, z[1] * size, pivot[1]],
        [x[2] * size, y[2] * size, z[2] * size, pivot[2]],
    ]
}

fn snap(value: f64, step: f64) -> f64 {
    (value / step).round() * step
}

/// World-space middle of the selected, built bodies supplied by the caller.
pub fn selection_pivot<'a>(bodies: impl Iterator<Item = &'a SceneBody>) -> Option<V3> {
    let mut corners = bodies.flat_map(SceneBody::corners);
    let first = corners.next()?;
    let (mut low, mut high) = (first, first);
    for p in corners {
        for i in 0..3 {
            low[i] = low[i].min(p[i]);
            high[i] = high[i].max(p[i]);
        }
    }
    Some(std::array::from_fn(|i| (low[i] + high[i]) / 2.))
}

impl SceneBody {
    fn corners(&self) -> impl Iterator<Item = V3> + '_ {
        (0..8).map(move |i| {
            let corner = std::array::from_fn(|k| {
                f64::from(if i & (1 << k) == 0 { self.mesh.min[k] } else { self.mesh.max[k] })
            });
            apply(&self.matrix, corner)
        })
    }

    fn wholly_inside(&self, cam: &OrbitCamera, aspect: f64) -> bool {
        self.corners().all(|p| cam.project(p, aspect).is_some_and(|(xy, depth)| {
            cam.draws_depth(depth) && xy[0].abs() <= 1.0 && xy[1].abs() <= 1.0
        }))
    }
}

impl State {
    fn take_clipped_additions(&mut self) -> bool {
        if self.added.is_empty() { return false; }
        let aspect = self.aspect();
        let mut clipped = false;
        for shown in &self.shown {
            if self.added.remove(&shown.body.id) {
                clipped |= !shown.body.wholly_inside(&self.camera, aspect);
            }
        }
        clipped
    }

    fn should_frame_layout(&self, clipped: bool, bodies: bool) -> bool {
        self.fit_sketch_on_layout || (self.sketch.is_none() && (clipped || (self.fit_pending && bodies)))
    }

    fn reset_camera(&mut self, frame_bodies: bool) {
        self.leave_sketch();
        self.hover_pointer = None;
        self.hover_part = None;
        self.pressed_part = None;
        self.overlays_dirty = true;
        self.camera = OrbitCamera::default();
        self.hover = None;
        self.hover_handle = None;
        self.drag = Drag::None;
        self.added.clear();
        self.fit_pending = frame_bodies;
    }

    fn toggle_perspective(&mut self) -> bool {
        let on = self.model_camera_mut().toggle_perspective();
        if !on {
            let target = self.model_camera().target;
            let radius = self.shown.iter().flat_map(|shown| shown.body.corners())
                .map(|point| length(sub(point, target))).fold(0., f64::max);
            let camera = self.model_camera_mut();
            // Perspective zoom can put the eye inside a solid. Parallel scale is
            // independent of distance, so recover a view from outside the scene.
            camera.distance = camera.distance.max(radius * 1.08);
        }
        on
    }

    fn aspect(&self) -> f64 {
        (self.rect.size.x / self.rect.size.y.max(1.0)).max(0.01)
    }

    /// The ray under a pointer position given in window coordinates.
    fn ray_at(&self, abs: Vec2d) -> (V3, V3) {
        window_ray(&self.camera, self.rect, self.aspect(), abs)
    }

    /// A world point in window coordinates.
    fn to_window(&self, p: V3) -> Option<[f64; 2]> {
        let (ndc, _) = self.camera.project(p, self.aspect())?;
        Some(self.window_xy(ndc))
    }

    fn window_xy(&self, ndc: [f64; 2]) -> [f64; 2] {
        window_xy(self.rect, ndc)
    }

    fn segment_hit_distance(&self, pointer: [f64; 2], a: [f64; 2], b: [f64; 2]) -> Option<f64> {
        // Clip the centreline before applying the screen-space grab tolerance.
        let min = [self.rect.pos.x, self.rect.pos.y];
        let max = [min[0] + self.rect.size.x, min[1] + self.rect.size.y];
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for k in 0..2 {
            let step = b[k] - a[k];
            if step == 0.0 {
                if !(min[k]..=max[k]).contains(&a[k]) { return None }
            } else {
                let enter = (min[k] - a[k]) / step;
                let exit = (max[k] - a[k]) / step;
                lo = lo.max(enter.min(exit));
                hi = hi.min(enter.max(exit));
            }
        }
        let point = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
        (lo <= hi).then(|| dist_point_segment_2d(pointer, point(lo), point(hi)))
    }

    /// The nearest body a ray hits, and where.
    fn pick(&self, o: V3, d: V3) -> Option<(u64, V3)> {
        self.surface(o, d).map(|hit| (hit.body.id, add(o, scale(d, hit.distance))))
    }

    fn surface(&self, o: V3, d: V3) -> Option<SurfaceHit<'_>> {
        let mut best = None;
        self.visit_surfaces(o,d,false,|hit| {
            let distance = hit.distance;
            best = Some(hit);
            distance
        });
        best
    }

    /// The visitor returns the farthest depth still of interest. A normal click
    /// narrows it at each nearer surface; Select Other keeps the whole ray.
    fn visit_surfaces<'a>(&'a self, o: V3, d: V3, both_sides: bool, mut visit: impl FnMut(SurfaceHit<'a>) -> f64) {
        let mut far = f64::INFINITY;
        let forward_component = dot(d, self.camera.basis().2);
        for shown in &self.shown {
            let m = &shown.body.matrix;
            let mesh = &shown.body.mesh;
            let (lo, ld) = (to_local_point(m, o), to_local_dir(m, d));
            let (min, max) = (mesh.min.map(f64::from), mesh.max.map(f64::from));
            let Some(enter) = ray_box(lo, ld, min, max) else {
                continue;
            };
            if enter > far {
                continue;
            }
            let section = self.sections.get(&shown.body.id);
            let candidates = shown.render.picking.triangles.query(|bounds| bounds.ray(lo, ld, far));
            #[cfg(test)]
            picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
            for i in candidates {
                let tri = &mesh.indices[3 * i..3 * i + 3];
                let p = |i: u32| mesh.positions[i as usize].map(f64::from);
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(p);
                let Some(t) = ray_triangle_sided(lo, ld, a, b, c, both_sides) else { continue };
                if self.camera.draws_depth(t * forward_component)
                    && t < far
                    && section.is_none_or(|s| s.plane.keeps_hit([a, b, c], add(lo, scale(ld, t))))
                {
                    far = visit(SurfaceHit { body: &shown.body, triangle: Some(i), distance: t });
                }
            }
            if let Some(section) = section {
                let candidates = section.picking.query(|bounds| bounds.ray(lo, ld, far));
                #[cfg(test)]
                picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
                for i in candidates {
                    let [a, b, c] = section.triangles[i];
                    if let Some(t) = ray_triangle_sided(lo, ld, a, b, c, both_sides) {
                        if self.camera.draws_depth(t * forward_component) && t < far {
                            far = visit(SurfaceHit { body: &shown.body, triangle: None, distance: t });
                        }
                    }
                }
            }
        }
    }

    fn highlighted(&self, id: u64) -> bool {
        self.selection.contains(&id) || self.marked.contains(&id)
    }

    fn body_style(&self, id: u64) -> BodyStyle {
        if self.sketch.is_some() {
            return BodyStyle {
                tint: vec4(0.88, 0.88, 0.88, 0.5),
                edge: vec4(0.52, 0.52, 0.52, 1.0),
                width: 1.0,
            };
        }
        let hovered = self.hover == Some(id);
        if self.highlighted(id) {
            let [r, g, b] = SELECT_COLOR;
            return BodyStyle {
                tint: vec4(r, g, b, if hovered { 0.54 } else { 0.45 }),
                edge: vec4(r * 0.55, g * 0.55, b * 0.75, 1.0),
                width: 2.0,
            };
        }
        BodyStyle {
            tint: if hovered { vec4(1.0, 1.0, 1.0, 0.16) } else { vec4(0.0, 0.0, 0.0, 0.0) },
            edge: vec4(0.13, 0.15, 0.18, 1.0),
            width: 1.25,
        }
    }

    /// The middle of the selected bodies, where the handles sit.
    fn pivot(&self) -> Option<V3> {
        selection_pivot(self.shown.iter().map(|s| &s.body).filter(|b| self.selection.contains(&b.id)))
    }

    /// A handle's length in the world, so that it keeps its size on screen.
    fn handle_size(&self, pivot: V3) -> f64 {
        let depth = dot(sub(pivot, self.camera.eye()), self.camera.basis().2).max(self.camera.clip_planes().0);
        self.camera.units_per_point(depth, self.rect.size.y) * self.rect.size.y * HANDLE_SIZE
    }

    fn handle_visible(&self, handle: Handle, pivot: V3, size: f64) -> bool {
        if self.sketch.is_some() { return false; }
        let depth = dot(sub(pivot, self.camera.eye()), self.camera.basis().2);
        // Keep the whole handle, including the ring tube, inside the drawable depth range.
        let radius = size * 1.02;
        if ![depth - radius, depth + radius].into_iter()
            .all(|z| self.camera.draws_depth(z * f64::from(HANDLE_DEPTH_SCALE))) {
            return false;
        }
        match handle {
            Handle::Arrow(i) => {
                let tip = add(pivot, scale(axis(i), size));
                self.to_window(pivot).zip(self.to_window(tip)).is_some_and(|(a, b)| {
                    (a[0] - b[0]).hypot(a[1] - b[1]) >= 12.0
                })
            }
            Handle::Section => true,
            Handle::Ring(i) => {
                let sight = if self.camera.perspective() {
                    normalize(sub(self.camera.eye(), pivot))
                } else {
                    self.camera.basis().2
                };
                sight[i].abs() >= 8.0_f64.to_radians().sin()
            }
        }
    }

    /// The handle under the pointer, if the tool shows handles.
    fn handle_at(&self, abs: Vec2d) -> Option<Handle> {
        if self.face_only_picking { return None; }
        HANDLE_LAYERS.iter().rev().find_map(|layer| match layer {
            HandleLayer::Object if self.tool != Tool::Select => self.handle_at_pivot(abs, self.pivot()?),
            HandleLayer::Section if self.section_handle_at(abs) => Some(Handle::Section),
            _ => None,
        })
    }

    fn handle_at_pivot(&self, abs: Vec2d, pivot: V3) -> Option<Handle> {
        let size = self.handle_size(pivot);
        let pointer = [abs.x, abs.y];
        let mut best: Option<(Handle, f64)> = None;
        let mut consider = |handle: Handle, a: V3, b: V3| {
            let (Some(a), Some(b)) = (self.to_window(a), self.to_window(b)) else {
                return;
            };
            let Some(d) = self.segment_hit_distance(pointer, a, b) else { return };
            if d < HANDLE_REACH && best.is_none_or(|(_, e)| d < e) {
                best = Some((handle, d));
            }
        };
        match self.tool {
            Tool::Select => {}
            Tool::Move => {
                for i in 0..3 {
                    if !self.handle_visible(Handle::Arrow(i), pivot, size) { continue; }
                    consider(Handle::Arrow(i), add(pivot, scale(axis(i), size * 0.12)), add(pivot, scale(axis(i), size)));
                }
            }
            Tool::Rotate => {
                for i in 0..3 {
                    if !self.handle_visible(Handle::Ring(i), pivot, size) { continue; }
                    let (u, v) = plane_basis(axis(i));
                    let n = 48;
                    let point = |k: usize| {
                        let a = k as f64 / n as f64 * std::f64::consts::TAU;
                        add(pivot, add(scale(u, size * a.cos()), scale(v, size * a.sin())))
                    };
                    for k in 0..n {
                        consider(Handle::Ring(i), point(k), point(k + 1));
                    }
                }
            }
        }
        best.map(|(handle, _)| handle)
    }

    /// The angle of the pointer round `axis` through `pivot`, radians.
    fn angle_at(&self, abs: Vec2d, axis_index: usize, pivot: V3) -> Option<f64> {
        let (o, d) = self.ray_at(abs);
        let n = axis(axis_index);
        let t = ray_plane(o, d, pivot, n).or_else(|| ray_plane(o, d, pivot, scale(n, -1.0)))?;
        let p = sub(add(o, scale(d, t)), pivot);
        let (u, v) = plane_basis(n);
        Some(dot(p, v).atan2(dot(p, u)))
    }

    /// Turns a press that moved far enough into the corresponding drag.
    fn drag_from_press(&self, abs_start: Vec2d, body: Option<u64>, handle: Option<Handle>, pan: bool) -> Drag {
        if pan {
            return Drag::Pan;
        }
        if handle == Some(Handle::Section) {
            return self.start_section_drag(abs_start);
        }
        let pivot = self.pivot();
        match (handle, pivot) {
            (Some(Handle::Arrow(i)), Some(pivot)) => {
                let (o, d) = self.ray_at(abs_start);
                if let Some(start) = line_param_nearest_ray(pivot, axis(i), o, d) {
                    return Drag::MoveAxis { axis: i, pivot, start };
                }
            }
            (Some(Handle::Ring(i)), Some(pivot)) => {
                if let Some(start) = self.angle_at(abs_start, i, pivot) {
                    return Drag::Rotate { axis: i, pivot, last: start, turned: 0.0 };
                }
            }
            _ => {}
        }
        if handle.is_some() {
            return Drag::None;
        }
        // With the Move tool a selected body slides over the ground.
        if !self.face_only_picking && self.tool == Tool::Move && body.is_some_and(|id| self.selection.contains(&id)) {
            let (o, d) = self.ray_at(abs_start);
            if let Some((_, anchor)) = self.pick(o, d) {
                // At the horizon the starting ray cannot locate a point on the drag plane.
                // Starting anyway lets the first tilted ray move the body toward the eye.
                if ray_plane(o, d, anchor, axis(1)).is_none() {
                    return Drag::None;
                }
                return Drag::MovePlane { anchor };
            }
        }
        Drag::Orbit
    }

    fn zoom_at_pointer(&mut self, factor: f64, at: Vec2d) {
        let rect = self.rect;
        let delta = at - (rect.pos + rect.size * 0.5);
        let depth = if self.camera.perspective() {
            let (origin, ray) = self.ray_at(at);
            self.pick(origin, ray)
                .map_or(self.camera.distance, |(_, p)| dot(sub(p, origin), self.camera.basis().2))
        } else {
            self.camera.distance
        };
        self.camera.zoom_at(factor, delta.x, delta.y, rect.size.y, depth);
    }

    fn pointer_tap_down(&mut self, at: Vec2d, primary: bool, shift: bool, pan: bool, second: bool) {
        let previous = self.last_click_body.take();
        self.double_press = second && primary && (self.sketch.is_some()
            || previous.is_some() && previous == self.target_at(at, false).0);
        self.pointer_down(at, primary, shift, pan);
    }

    fn pointer_down(&mut self, abs: Vec2d, primary: bool, shift: bool, pan: bool) {
        self.last_abs = abs;
        self.pressed_part = None;
        self.double_press &= primary && !shift && !self.surface_picking && !self.face_only_picking;
        self.drag = if let Some(mode) = &mut self.sketch {
            mode.pointer = None;
            let candidate = if primary && self.point_dragging {
                self.drag_point_at(abs)
            } else {
                None
            };
            Drag::SketchPressed { primary, shift, pan, candidate }
        } else {
            let handle = if primary { self.handle_at(abs) } else { None };
            let (body, part) = if matches!(handle, Some(Handle::Arrow(_) | Handle::Ring(_))) {
                (None, None)
            } else {
                if pan || self.double_press { self.target_at(abs, true) } else { self.pointer_target(abs) }
            };
            self.pressed_part = part;
            Drag::Pressed { body, handle, primary, shift, pan }
        };
    }

    fn pointer_move(&mut self, start: Vec2d, abs: Vec2d, free: bool, emit: &mut impl FnMut(ViewportAction)) {
        let moved = abs - start;
        let past_threshold = moved.x.abs().max(moved.y.abs()) >= DRAG_START;
        match self.drag {
            Drag::Pressed { .. } | Drag::SketchPressed { .. } if !past_threshold => return,
            Drag::SketchPressed { candidate: Some(point), .. } if self.point_dragging => {
                self.drag = Drag::SketchPoint { point, last_alt: free };
                emit(ViewportAction::SketchDragBegin { index: point.index });
            }
            Drag::SketchPressed { shift, pan, .. } => {
                self.last_abs = start;
                self.drag = if shift || pan { Drag::Pan } else { Drag::Orbit };
            }
            Drag::Pressed { body, handle, shift, pan, .. } => {
                // Shift-drag on empty space pans; on a body or handle Shift only means "add".
                self.last_abs = start;
                self.drag = self.drag_from_press(start, body, handle, pan || (shift && body.is_none() && handle.is_none()));
                if matches!(self.drag, Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. }) {
                    emit(ViewportAction::DragBegin);
                }
            }
            _ => {}
        }
        self.drag_to(abs, start, free, emit);
    }

    fn pointer_up(&mut self, start: Vec2d, abs: Vec2d, free: bool, is_over: bool, emit: &mut impl FnMut(ViewportAction)) {
        // Include a final position delivered only on release, without repeating the last point move.
        if !matches!(self.drag, Drag::SketchPoint { last_alt, .. } if abs == self.last_abs && free == last_alt) {
            self.pointer_move(start, abs, free, emit);
        }
        let drag = std::mem::take(&mut self.drag);
        if let Drag::SketchPressed { primary: true, shift, .. } = drag {
            if is_over && (self.projected_sketch_picking || self.label_picking && self.point_dragging) {
                let mut label = self.label_picking.then(|| self.label_at(abs)).flatten();
                if let Some(mode) = &mut self.sketch {
                    let previous = std::mem::replace(&mut mode.last_pick_label, label);
                    // Selecting geometry redraws the sketch. A rapid second click
                    // can arrive while the first click's label plates are being laid out.
                    let double = self.double_press && self.label_picking && previous.is_some()
                        && label.is_none_or(|id| Some(id) == previous);
                    if double { label = previous; }
                    if label.is_none() { mode.pointer = Some((abs, free)); }
                    let plane = mode.plane;
                    let projection = SketchProjection::new(self, plane);
                    emit(ViewportAction::SketchPick { at: [abs.x, abs.y], label, additive: shift, double, projection });
                }
                return;
            }
        }
        if let Drag::Pressed { primary: true, shift, .. } | Drag::SketchPressed { primary: true, shift, .. } = drag {
            if let Some(id) = self.label_at(abs).filter(|_| is_over && self.label_picking) {
                self.pressed_part = None;
                let plane_hit = self.sketch_plane_hit(abs);
                emit(ViewportAction::LabelClick { id, additive: shift, plane_hit });
                return;
            }
        }
        match drag {
            Drag::SketchPoint { .. } => emit(ViewportAction::SketchDragEnd),
            Drag::SketchPressed { primary, shift, pan, .. } => {
                if pan && !primary && is_over {
                    emit(ViewportAction::Context { at:abs,body:None,hit:None });
                } else if primary && is_over {
                    if let Some(mode) = &mut self.sketch { mode.pointer = Some((abs, free)); }
                    if let Some(hit) = self.sketch_hit(abs, free) {
                        let raw = self.unsnapped_sketch_pointer().unwrap_or(hit.point);
                        emit(ViewportAction::SketchClick { point: hit.point, raw, snap: hit.snap, reach: hit.reach, additive: shift, double: self.double_press });
                    }
                }
            }
            Drag::Pressed { body, handle, shift, pan, primary } => {
                // A click. On a handle it does nothing; elsewhere it picks.
                if pan && is_over && matches!(drag, Drag::Pressed { primary: false, .. }) {
                    emit(ViewportAction::Context { at: abs, body, hit: self.pressed_part.take() });
                } else if !pan && matches!(handle, None | Some(Handle::Section)) && is_over {
                    if self.double_press && !shift {
                        if let Some(hit) = self.pressed_part.take() {
                            emit(ViewportAction::Inspect(hit));
                            return;
                        }
                    }
                    if primary && !shift { self.last_click_body = body; }
                    emit(ViewportAction::Pick { id: body, additive: shift });
                    if let Some(h) = self.pressed_part.take().filter(|_| self.parts_active()) {
                        emit(ViewportAction::PickPart {
                            body: h.body, part: h.part, point: h.point, normal: h.normal, additive: shift,
                        });
                    } else if self.surface_picking && !self.face_only_picking && self.parts_active() && body.is_some() {
                        let (o, d) = self.ray_at(start);
                        if let Some(hit) = self.surface(o, d).filter(|hit| Some(hit.body.id) == body) {
                            let point = to_local_point(&hit.body.matrix, add(o, scale(d, hit.distance)));
                            let cap = self.sections.get(&hit.body.id)
                                .filter(|_| hit.triangle.is_none()).map(|cut| cut.section);
                            emit(ViewportAction::PickSurface { body: hit.body.id, point, cap });
                        }
                    }
                }
            }
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } => {
                emit(ViewportAction::DragEnd);
            }
            Drag::MoveSection { .. } | Drag::Orbit | Drag::Pan | Drag::None => {}
        }
    }

    fn drag_to(&mut self, abs: Vec2d, start_abs: Vec2d, free: bool, emit: &mut impl FnMut(ViewportAction)) {
        let delta = abs - self.last_abs;
        self.last_abs = abs;
        let (o, d) = self.ray_at(abs);
        let height = self.rect.size.y;
        let camera = &self.camera;
        match &mut self.drag {
            Drag::MoveSection { pivot, normal, last } => {
                let by = if let Some(previous) = last {
                    let Some(next) = line_param_nearest_ray(*pivot, *normal, o, d) else { return };
                    next - std::mem::replace(previous, next)
                } else {
                    let depth = dot(sub(*pivot, camera.eye()), camera.basis().2);
                    -delta.y * camera.units_per_point(depth, height)
                };
                if by.is_finite() && by != 0.0 {
                    emit(ViewportAction::SectionMoved { by });
                }
            }
            Drag::SketchPoint { last_alt, .. } => {
                *last_alt = free;
                if let Some(hit) = self.sketch_hit(abs, free) {
                    emit(ViewportAction::SketchDrag { point: hit.point, snap: hit.snap, reach: hit.reach });
                }
            }
            Drag::Orbit if delta.x != 0.0 || delta.y != 0.0 => {
                self.camera.orbit(delta.x, delta.y);
                emit(ViewportAction::Navigated("Orbited view"));
            }
            Drag::Pan if delta.x != 0.0 || delta.y != 0.0 => {
                self.camera.pan(delta.x, delta.y, height);
                emit(ViewportAction::Navigated("Panned view"));
            }
            Drag::MoveAxis { axis: i, pivot, start } => {
                if let Some(now) = line_param_nearest_ray(*pivot, axis(*i), o, d) {
                    let by = if free { now - *start } else { snap(now - *start, MOVE_SNAP) };
                    emit(ViewportAction::MoveBy { delta: scale(axis(*i), by) });
                }
            }
            Drag::MovePlane { anchor } => {
                if let Some(t) = ray_plane(o, d, *anchor, [0.0, 1.0, 0.0]).or_else(|| ray_plane(o, d, *anchor, [0.0, -1.0, 0.0])) {
                    let p = add(o, scale(d, t));
                    let mut by = [p[0] - anchor[0], 0.0, p[2] - anchor[2]];
                    if abs == start_abs {
                        by = [0.0; 3];
                    } else if !free {
                        by = [snap(by[0], MOVE_SNAP), 0.0, snap(by[2], MOVE_SNAP)];
                    }
                    emit(ViewportAction::MoveBy { delta: by });
                }
            }
            Drag::Rotate { axis: i, pivot, last, turned, .. } => {
                let (i, pivot) = (*i, *pivot);
                // Sum the small steps, so that a drag can go round more than once.
                let (o2, d2) = (o, d);
                let n = axis(i);
                let hit = ray_plane(o2, d2, pivot, n).or_else(|| ray_plane(o2, d2, pivot, scale(n, -1.0)));
                if let Some(t) = hit {
                    let p = sub(add(o2, scale(d2, t)), pivot);
                    let (u, v) = plane_basis(n);
                    let now = dot(p, v).atan2(dot(p, u));
                    let mut step = now - *last;
                    if step > std::f64::consts::PI {
                        step -= std::f64::consts::TAU;
                    } else if step < -std::f64::consts::PI {
                        step += std::f64::consts::TAU;
                    }
                    *last = now;
                    *turned += step;
                    let degrees = turned.to_degrees();
                    let degrees = if abs == start_abs { 0.0 } else if free { degrees } else { snap(degrees, ROTATE_SNAP) };
                    emit(ViewportAction::RotateBy { axis: i, degrees });
                }
            }
            Drag::None | Drag::Pressed { .. } | Drag::SketchPressed { .. } | Drag::Orbit | Drag::Pan => {}
        }
    }
}

impl SolidViewport {
    /// Replaces the displayed sketches, retaining buffers for unchanged geometry Arcs.
    pub fn set_sketches(&mut self, cx: &mut Cx, sketches: Vec<SceneSketch>) {
        self.state.set_sketches(cx, sketches);
        self.area.redraw(cx);
    }

    /// Enables primary drags of snap points while editing a sketch.
    pub fn set_point_dragging(&mut self, cx: &mut Cx, on: bool) {
        self.state.point_dragging = on;
        if !on && matches!(self.state.drag, Drag::SketchPoint { .. }) {
            self.state.drag = Drag::None;
            cx.widget_action(self.uid, ViewportAction::SketchDragEnd);
        }
    }

    /// Faces the plane and frames the bodies and edited sketch. Starts with no snap points.
    pub fn enter_sketch(&mut self, cx: &mut Cx, plane: SketchPlane) {
        self.state.enter_sketch(plane);
        self.area.redraw(cx);
    }

    /// Supplies point targets in the current plane's (u, v) coordinates, in millimetres.
    pub fn set_snap_points(&mut self, cx: &mut Cx, points: Vec<[f64; 2]>) {
        if let Some(mode) = &mut self.state.sketch {
            mode.points = points;
            self.area.redraw(cx);
        }
    }

    /// Restores the camera saved when sketching began and drops the plane's snap targets.
    pub fn leave_sketch(&mut self, cx: &mut Cx) {
        self.state.leave_sketch();
        self.area.redraw(cx);
    }

    pub fn in_sketch(&self) -> bool {
        self.state.sketch.is_some()
    }

    /// Shows these bodies. A body whose mesh is the one already shown keeps its GPU buffers.
    pub fn set_scene(&mut self, cx: &mut Cx, bodies: Vec<SceneBody>) {
        self.state.scene_wanted = bodies;
        self.publish_scene(cx);
    }

    fn publish_scene(&mut self, cx: &mut Cx) {
        self.state.prepare_scene_buffers(cx);
        let previous: std::collections::HashMap<_, _> = self.state.shown.iter().map(|shown| (shown.body.id, shown)).collect();
        let shown: Vec<_> = self.state.scene_wanted.iter().filter_map(|body| {
            if let Some(render) = self.state.cached_render(&body.mesh) {
                Some(Shown { body: body.clone(), render })
            } else {
                let old = previous.get(&body.id)?;
                Some(Shown { body: old.body.clone(), render: old.render.clone() })
            }
        }).collect();
        let same_placement = |body: &SceneBody, shown: &Shown| {
            body.id == shown.body.id && body.matrix == shown.body.matrix && Arc::ptr_eq(&body.mesh, &shown.body.mesh)
        };
        let changed = shown.len() != self.state.shown.len()
            || !shown.iter().zip(&self.state.shown).all(|(body, shown)| same_placement(&body.body, shown));
        if changed {
            self.state.overlays_dirty = true;
            self.state.refresh_hover |= self.state.parts_active();
            if let Some(hit) = self.state.pressed_part {
                let old = self.state.shown.iter().find(|s| s.body.id == hit.body);
                let new = shown.iter().find(|b| b.body.id == hit.body);
                if !old.zip(new).is_some_and(|(shown, body)| same_placement(&body.body, shown)) {
                    self.state.pressed_part = None;
                }
            }
        }
        self.state.shown = shown;
        self.state.render_cache.retain(|_, (mesh, _)| mesh.strong_count() != 0);
        if changed && self.state.section.is_some() {
            self.state.sync_sections(cx);
            self.state.refresh_hover = true;
        }
        if self.state.hover.is_some_and(|id| !self.state.shown.iter().any(|s| s.body.id == id)) {
            self.state.hover = None;
        }
        self.area.redraw(cx);
    }

    pub fn set_selection(&mut self, cx: &mut Cx, ids: &[u64]) {
        if self.state.selection != ids {
            self.state.selection = ids.to_vec();
            self.area.redraw(cx);
        }
    }

    /// Highlight the roots of selected inputs without giving them handles.
    pub fn set_marked(&mut self, cx: &mut Cx, ids: &[u64]) {
        if self.state.marked != ids {
            self.state.marked = ids.to_vec();
            self.area.redraw(cx);
        }
    }

    fn end_press(&mut self, cx: &mut Cx) {
        match std::mem::take(&mut self.state.drag) {
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } =>
                cx.widget_action(self.uid, ViewportAction::DragEnd),
            Drag::SketchPoint { .. } => cx.widget_action(self.uid, ViewportAction::SketchDragEnd),
            _ => {}
        }
        self.state.pressed_part = None;
    }

    pub fn set_tool(&mut self, cx: &mut Cx, tool: Tool) {
        if self.state.tool != tool {
            self.end_press(cx);
            self.state.tool = tool;
            if self.state.part_picking {
                self.state.pressed_part = None;
                self.state.hover_part = None;
                self.state.overlays_dirty = true;
                self.state.refresh_hover = true;
            }
            self.state.hover_handle = None;
            self.area.redraw(cx);
        }
    }

    pub fn tool(&self) -> Tool {
        self.state.tool
    }

    /// Frames the bodies, or the Active and Defined sketch geometry if the scene has no bodies.
    pub fn fit(&mut self, cx: &mut Cx) {
        self.state.fit_scene(false);
        self.state.refresh_hover |= self.state.parts_active();
        self.area.redraw(cx);
    }

    pub fn standard_view(&mut self, cx: &mut Cx, view: StandardView) {
        self.state.camera.set_standard(view);
        if self.in_sketch() { self.area.redraw(cx); } else { self.fit(cx); }
    }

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

    fn draw_object_handles(&mut self, cx: &mut Cx2d, depth_band: f32) {
        let s = &self.state;
        // The handles of the active tool, in front of everything.
        if s.face_only_picking { return; }
        let Some(pivot) = s.pivot() else {
            return;
        };
        let size = s.handle_size(pivot);
        let active = match &s.drag {
            Drag::MoveAxis { axis, .. } => Some(Handle::Arrow(*axis)),
            Drag::Rotate { axis, .. } => Some(Handle::Ring(*axis)),
            _ => s.hover_handle,
        };
        let (mesh, make): (&Option<Geometry>, fn(usize) -> Handle) = match s.tool {
            Tool::Select => return,
            Tool::Move => (&s.arrow, Handle::Arrow),
            Tool::Rotate => (&s.ring, Handle::Ring),
        };
        let Some(mesh) = mesh else {
            return;
        };
        for i in 0..3 {
            let c = AXIS_COLORS[i];
            if !s.handle_visible(make(i), pivot, size) { continue; }
            let lit = active == Some(make(i));
            self.draw_body.model = s.camera.model_matrix(&handle_matrix(i, pivot, size));
            self.draw_body.color = vec4(c[0], c[1], c[2], 1.0);
            self.draw_body.tint = if lit { vec4(1.0, 0.82, 0.18, 1.0) } else { vec4(c[0], c[1], c[2], 0.82) };
            self.draw_body.tune = vec4(HANDLE_DEPTH_SCALE, 0.0, 0.0, depth_band);
            self.draw_body.draw(cx, mesh);
        }
    }
}

impl Widget for SolidViewport {
    fn semantics_parts(&self, _: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if self.state.sketch.is_some() || !self.state.label_picking { return; }
        for &(id,plate) in &self.state.label_plates {
            if let Some(label)=self.state.labels.iter().find(|l|l.id==id && matches!(l.look,LabelLook::Dimension|LabelLook::Picked)) {
                out.push((id,None,a11y_tree::Node {
                    role:a11y_tree::Role::Button, name:label.text.clone(),
                    bounds:makepad_widgets::makepad_platform::a11y::semantic_rect(plate),
                    actions:a11y_tree::Actions::PRESS, ..Default::default()
                }));
            }
        }
    }

    fn handle_action(&mut self,cx:&mut Cx,request:&a11y_tree::ActionRequest,_:&mut Scope)->a11y_tree::ActionResult {
        if request.action==a11y_tree::Actions::PRESS && self.state.label_picking && self.state.sketch.is_none() {
            if let Some(id)=cx.a11y.action_part_key(request.node).filter(|id|self.state.label_plates.iter().any(|(key,_)|key==id)) {
                cx.widget_action(self.uid,ViewportAction::LabelClick {id,additive:false,plane_hit:None});
                return a11y_tree::ActionResult::Handled;
            }
        }
        a11y_tree::ActionResult::Unhandled
    }

    /// One node for the whole view, so that scripts and assistive tools find its rectangle.
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Canvas;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "3D view");
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return DrawStep::done();
        }
        self.state.refresh_hover |= self.state.rect != rect && self.state.parts_active();
        self.state.rect = rect;
        let clipped = self.state.take_clipped_additions();
        let complete_scene = !self.state.shown.is_empty()
            && self.state.scene_wanted.len() == self.state.shown.len()
            && self.state.scene_wanted.iter().zip(&self.state.shown).all(|(wanted, shown)| {
                wanted.id == shown.body.id && Arc::ptr_eq(&wanted.mesh, &shown.body.mesh)
            });
        if self.state.should_frame_layout(clipped, complete_scene) {
            if self.in_sketch() || !self.state.sketches.is_empty() {
                self.state.fit_sketch_on_layout = false;
            }
            if complete_scene { self.state.fit_pending = false; }
            self.state.fit_scene(self.in_sketch());
            self.state.refresh_hover |= self.state.parts_active();
        }
        if std::mem::take(&mut self.state.refresh_hover) {
            if let Some(abs) = self.state.hover_pointer {
                self.state.update_hover(abs);
            }
        }
        self.state.sync_overlays(cx);
        let dpi = cx.current_dpi_factor();
        let camera = &self.state.camera;
        let (near, far) = camera.clip_planes();
        let view = camera.view_matrix();
        let aspect = self.state.aspect();
        let projection = if let Some(h) = camera.parallel_half_height() {
            // Symmetric orthographic projection, with drawable depths mapped to 0..1 on Metal.
            Mat4f { v: [
                (1.0 / (h * aspect)) as f32, 0., 0., 0.,
                0., (1.0 / h) as f32, 0., 0.,
                0., 0., (1.0 / (near - far)) as f32, 0.,
                0., 0., (near / (near - far)) as f32, 1.,
            ] }
        } else {
            Mat4f::perspective(camera.fov_y as f32, aspect as f32, near as f32, far as f32)
        };
        self.pass.set_camera(cx, view, projection);

        cx.make_child_pass(&self.pass);
        cx.begin_pass(&self.pass, None);
        self.draw_list.begin_always(cx);
        self.draw_scene(cx, dpi);
        self.draw_list.end(cx);
        cx.end_pass(&self.pass);

        self.draw_image.draw_vars.set_texture(0, &self.color_texture);
        self.draw_image.draw_abs(cx, rect);
        self.area = self.draw_image.area();
        cx.set_pass_area(&self.pass, self.area);
        self.draw_labels(cx);
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if matches!(event, Event::Signal) {
            if self.state.take_scene_buffers(cx) { self.publish_scene(cx); }
            if self.state.receive_section(cx) { self.area.redraw(cx); }
            if self.state.receive_overlays(cx) { self.area.redraw(cx); }
        }
        if matches!(event, Event::KeyDown(_) | Event::A11yAction(_) | Event::Scroll(_))
            || matches!(event, Event::MouseDown(m) if !self.area.rect(cx).contains(m.abs)) {
            self.state.last_click_body = None;
        }
        let uid = self.uid;
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                if self.in_sketch() {
                    if let Some(a) = self.state.sketch_hover(fe.abs, fe.modifiers.alt) { cx.widget_action(uid, a); }
                    cx.set_cursor(MouseCursor::Default);
                    self.area.redraw(cx);
                    return;
                }
                let before = self.state.hover_part;
                if self.state.update_hover(fe.abs) { self.area.redraw(cx); }
                if self.state.hover_part != before {
                    cx.widget_action(uid, ViewportAction::PartHover(self.state.hover_hit.filter(|_| self.state.hover_part.is_some())));
                }
                cx.set_cursor(if self.state.hover_handle.is_some() { MouseCursor::Hand } else { MouseCursor::Default });
            }
            Hit::FingerHoverOut(_) => {
                if let Some(mode) = &mut self.state.sketch {
                    mode.pointer = None;
                    self.area.redraw(cx);
                }
                self.state.hover_pointer = None;
                if self.state.hover_part.take().is_some() {
                    self.state.overlays_dirty = true;
                    self.area.redraw(cx);
                    cx.widget_action(uid, ViewportAction::PartHover(None));
                }
                if self.state.hover.is_some() || self.state.hover_handle.is_some() {
                    self.state.hover = None;
                    self.state.hover_handle = None;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) => {
                cx.set_key_focus(self.area);
                let button = fe.device.mouse_button();
                let primary = button.is_none_or(|b| b.is_primary());
                // The middle button orbits like the primary one; any other button pans.
                let pan = !primary && !button.is_some_and(|b| b.is_middle());
                self.state.pointer_tap_down(fe.abs, primary, fe.modifiers.shift, pan, fe.tap_count == 2);
                if matches!(self.state.drag, Drag::Pressed { handle: Some(Handle::Section), .. }) {
                    cx.widget_action(uid, ViewportAction::SectionDragBegin);
                }
                if self.in_sketch() { self.area.redraw(cx); }
            }
            Hit::FingerMove(fe) => {
                self.state.pointer_move(fe.abs_start, fe.abs, fe.modifiers.alt, &mut |a| cx.widget_action(uid, a));
                if self.state.parts_active() { self.state.update_hover(fe.abs); }
                self.area.redraw(cx);
            }
            Hit::FingerUp(fe) => {
                self.state.pointer_up(fe.abs_start, fe.abs, fe.modifiers.alt, fe.is_over, &mut |a| cx.widget_action(uid, a));
                if self.state.parts_active() { self.state.update_hover(fe.abs); }
                self.area.redraw(cx);
            }
            Hit::KeyDown(key) if key.key_code == KeyCode::Escape => {
                self.state.cancel_point_drag(&mut |a| cx.widget_action(uid, a));
            }
            Hit::FingerScroll(fe) => {
                let amount = if fe.scroll.y.abs() >= fe.scroll.x.abs() { fe.scroll.y } else { fe.scroll.x };
                if amount != 0.0 {
                    // A wheel notch is about 120 units, a touchpad sends many small ones.
                    cx.widget_action(uid, ViewportAction::Navigated("Zoomed view"));
                    let factor = (amount * 0.0015).exp();
                    self.state.zoom_at_pointer(factor, fe.abs);
                    if self.state.parts_active() { self.state.update_hover(fe.abs); }
                    self.area.redraw(cx);
                }
            }
            _ => {}
        }
    }
}

impl SolidViewportRef {
    /// Faces and sharp edges at the window position, ordered from front to back.
    pub fn parts_under_pointer(&self, at: Vec2d) -> Vec<PartHit> {
        self.borrow().map_or_else(Vec::new, |view| view.state.other_parts(at))
    }

    /// With part picking on, supplement body-only clicks with their surface point.
    pub fn set_surface_picking(&self, cx: &mut Cx, on: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            if inner.state.surface_picking != on {
                inner.end_press(cx);
                inner.state.surface_picking = on;
            }
        }
    }

    /// Consume a held section arrow, including a press still below the drag threshold.
    pub fn cancel_section_drag(&self, cx: &mut Cx) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        if !matches!(inner.state.drag, Drag::Pressed { handle: Some(Handle::Section), .. } | Drag::MoveSection { .. }) {
            return false;
        }
        inner.end_press(cx);
        true
    }

    /// Consume a Move or Rotate gesture so later motion and release cannot commit it.
    pub fn cancel_transform_drag(&self) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        let state = &mut inner.state;
        match state.drag {
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } |
            Drag::Pressed { handle: Some(Handle::Arrow(_) | Handle::Ring(_)), pan: false, .. } => {}
            Drag::Pressed { body: Some(id), handle: None, pan: false, .. }
                if !state.face_only_picking && state.tool == Tool::Move && state.selection.contains(&id) => {}
            _ => return false,
        }
        state.drag = Drag::None;
        state.pressed_part = None;
        true
    }

    pub fn end_press(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() { inner.end_press(cx); }
    }

    pub fn set_label_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.label_picking = on; }
    }

    /// Pick a finished sketch at its visible free-standing points or drawing curves.
    pub fn set_sketch_point_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.sketch_point_picking = on; }
    }

    /// Report projected sketch picks without enabling point drags.
    pub fn set_projected_sketch_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.projected_sketch_picking = on; }
    }

    pub fn set_point_dragging(&self, cx: &mut Cx, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_point_dragging(cx, on); }
    }

    pub fn set_sketches(&self, cx: &mut Cx, sketches: Vec<SceneSketch>) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_sketches(cx, sketches); }
    }

    pub fn enter_sketch(&self, cx: &mut Cx, plane: SketchPlane) {
        if let Some(mut inner) = self.borrow_mut() { inner.enter_sketch(cx, plane); }
    }

    pub fn set_snap_points(&self, cx: &mut Cx, points: Vec<[f64; 2]>) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_snap_points(cx, points); }
    }

    pub fn leave_sketch(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() { inner.leave_sketch(cx); }
    }

    pub fn in_sketch(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.in_sketch())
    }

    pub fn set_scene(&self, cx: &mut Cx, bodies: Vec<SceneBody>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_scene(cx, bodies);
        }
    }

    pub fn set_selection(&self, cx: &mut Cx, ids: &[u64]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_selection(cx, ids);
        }
    }

    pub fn set_marked(&self, cx: &mut Cx, ids: &[u64]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_marked(cx, ids);
        }
    }

    pub fn set_tool(&self, cx: &mut Cx, tool: Tool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_tool(cx, tool);
        }
    }

    pub fn fit(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.fit(cx);
        }
    }

    pub fn perspective(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.state.model_camera().perspective())
    }

    pub fn toggle_perspective(&self, cx: &mut Cx) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        inner.end_press(cx);
        let on = inner.state.toggle_perspective();
        inner.state.refresh_hover |= inner.state.parts_active();
        inner.area.redraw(cx);
        on
    }

    pub fn update_sketch_plane(&self, cx: &mut Cx, plane: SketchPlane) {
        if let Some(mut inner) = self.borrow_mut() {
            if let Some(mode) = &mut inner.state.sketch { mode.plane = plane; }
            inner.area.redraw(cx);
        }
    }

    pub fn frame_additions(&self, ids: Vec<u64>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.state.added.extend(ids);
        }
    }

    /// A root prepared during Open should participate in the first Fit.
    pub fn awaiting_open_fit(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.state.fit_pending)
    }

    /// Part identifiers emitted by picking refer to this generation.
    pub fn drawn_mesh(&self, id: u64) -> Option<Arc<MeshData>> {
        self.borrow()?.state.shown.iter().find(|shown| shown.body.id == id).map(|shown| shown.body.mesh.clone())
    }

    pub fn drawn_cap_section(&self, body: u64) -> Option<Section> {
        Some(self.borrow()?.state.sections.get(&body)?.section)
    }

    pub fn reset_camera(&self, cx: &mut Cx, frame_bodies: bool, frame_sketches: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.state.reset_camera(frame_bodies);
            inner.state.fit_sketch_on_layout = frame_sketches;
            inner.area.redraw(cx);
        }
    }

    pub fn standard_view(&self, cx: &mut Cx, view: StandardView) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.standard_view(cx, view);
        }
    }

    /// What the view reported in this batch of actions, in order.
    pub fn actions(&self, actions: &Actions) -> Vec<ViewportAction> {
        actions.filter_widget_actions_cast::<ViewportAction>(self.widget_uid()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_mode_subdues_every_body_and_ignores_highlights() {
        let mut s = State { selection: vec![1], marked: vec![2], ..Default::default() };
        let normal = vec4(0.0, 0.0, 0.0, 0.0);
        let hovered = vec4(1.0, 1.0, 1.0, 0.16);
        let [r, g, b] = SELECT_COLOR;
        let selected = vec4(r, g, b, 0.45);
        let selected_hover = vec4(r, g, b, 0.54);
        let ordinary_edge = vec4(0.13, 0.15, 0.18, 1.0);
        let selected_edge = vec4(r * 0.55, g * 0.55, b * 0.75, 1.0);
        let cases = [
            (1, selected, selected_hover, selected_edge, 2.0),
            (2, selected, selected_hover, selected_edge, 2.0),
            (3, normal, hovered, ordinary_edge, 1.25),
        ];
        for (id, tint, hover_tint, edge, width) in cases {
            for (hover, expected) in [(None, tint), (Some(id), hover_tint)] {
                s.hover = hover;
                let style = s.body_style(id);
                assert_eq!((style.tint, style.edge, style.width), (expected, edge, width));
            }
        }

        s.enter_sketch(SketchPlane { origin: [0.0; 3], u: axis(0), v: axis(1) });
        for id in [1, 2, 3] {
            for hover in [None, Some(id)] {
                s.hover = hover;
                let style = s.body_style(id);
                assert_eq!(style.tint, vec4(0.88, 0.88, 0.88, 0.5));
                assert_eq!(style.edge, vec4(0.52, 0.52, 0.52, 1.0));
                assert_eq!(style.width, 1.0);
            }
        }
        s.leave_sketch();
        assert_eq!(s.body_style(1).tint, selected);
        assert_eq!(s.body_style(2).tint, selected);
    }

    #[test]
    fn a_marked_body_is_highlighted_but_does_not_supply_a_pivot_or_start_a_move() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut s = State { marked: vec![1], tool: Tool::Move, ..Default::default() };
        s.shown.push(Shown {
            body: SceneBody { id: 1, color: [0; 3], matrix: IDENTITY, mesh: Arc::new(MeshData::default()) },
            render: Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx)),
        });
        assert!(s.highlighted(1));
        assert!(s.pivot().is_none());
        assert!(matches!(s.drag_from_press(dvec2(10.0, 10.0), Some(1), None, false), Drag::Orbit));
        s.selection = vec![1];
        s.marked.clear();
        assert!(s.highlighted(1));
        assert_eq!(s.pivot(), Some([0.0; 3]));
    }

    #[test]
    fn a_handle_clipped_by_its_draw_scale_cannot_be_grabbed() {
        let mut s = State::default();
        s.camera.toggle_perspective();
        s.camera.distance = 100.0;
        let pivot = add(s.camera.eye(), scale(s.camera.basis().2, 50.0));
        assert!(!s.handle_visible(Handle::Arrow(0), pivot, 3.0));
    }

    #[test]
    fn returning_to_parallel_pulls_the_eye_out_of_the_body_without_changing_scale() {
        let mut s = State::default();
        let mut cx = Cx::new(Box::new(|_, _| {}));
        s.shown.push(Shown {
            body: SceneBody {
                id: 1, color: [0; 3], matrix: IDENTITY,
                mesh: Arc::new(MeshData { min: [-10.; 3], max: [10.; 3], ..Default::default() }),
            },
            render: Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx)),
        });
        s.camera.target = [0.; 3];
        assert!(s.toggle_perspective());
        s.camera.zoom(0.01);
        let height = s.camera.units_per_point(s.camera.distance, 660.);
        assert!(!s.toggle_perspective());
        assert_eq!(s.camera.units_per_point(s.camera.distance, 660.), height);
        let depth = s.camera.project([0., 0., 10.], 1.4).unwrap().1;
        assert!(s.camera.draws_depth(depth));
    }

    #[test]
    fn an_end_on_arrow_and_an_edge_on_ring_are_hidden() {
        let mut s = State::default();
        s.camera.set_standard(StandardView::Front);
        s.rect.size = dvec2(800.0, 600.0);
        let p = s.camera.target;
        let size = s.handle_size(p);
        assert!(!s.handle_visible(Handle::Arrow(2), p, size));
        assert!(!s.handle_visible(Handle::Ring(0), p, size));
        assert!(s.handle_visible(Handle::Arrow(0), p, size));
        assert!(s.handle_visible(Handle::Ring(2), p, size));
    }

    #[test]
    fn a_handle_press_with_no_solution_never_starts_an_orbit() {
        let s = State::default();
        assert!(matches!(s.drag_from_press(dvec2(1.0, 1.0), None, Some(Handle::Arrow(0)), false), Drag::None));
    }

    #[test]
    fn release_applies_the_final_axis_position_before_ending_the_drag() {
        let mut s = State::default();
        s.rect.size = dvec2(800.0, 600.0);
        s.camera.set_standard(StandardView::Front);
        s.drag = Drag::MoveAxis { axis: 0, pivot: s.camera.target, start: 0.0 };
        let mut actions = Vec::new();
        s.pointer_up(dvec2(400.0, 300.0), dvec2(450.0, 300.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::MoveBy { delta }, ViewportAction::DragEnd] if delta[0] > 0.0));
    }

    #[test]
    fn a_distant_release_without_a_move_is_a_drag() {
        let mut s = State::default();
        let yaw = s.camera.yaw;
        s.drag = Drag::Pressed { body: None, handle: None, primary: true, shift: false, pan: false };
        let mut actions = Vec::new();
        s.pointer_up(dvec2(40.0, 30.0), dvec2(60.0, 30.0), false, true, &mut |a| actions.push(a));
        assert_ne!(s.camera.yaw, yaw);
        assert!(!actions.iter().any(|a| matches!(a, ViewportAction::Pick { .. })));
    }

    #[test]
    fn changing_documents_resets_the_camera_and_only_open_queues_a_fit() {
        let mut s = State::default();
        for open in [true, false] {
            s.camera.target = [10000.0; 3];
            s.camera.set_standard(StandardView::Right);
            s.camera.zoom(5.0);
            s.reset_camera(open);
            let default = OrbitCamera::default();
            assert_eq!(s.camera.target, default.target);
            assert_eq!(s.camera.eye(), default.eye());
            assert_eq!(s.fit_pending, open);
        }
    }

    #[test]
    fn an_opened_plate_that_arrives_after_its_boss_is_framed_once_it_is_drawn() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut state = State::default();
        state.rect.size = dvec2(800., 600.);
        state.added.extend([1, 2]);
        let mut boss = SceneBody { id: 2, color: [0; 3], matrix: IDENTITY,
            mesh: Arc::new(MeshData { min: [-2.;3], max: [2.;3], ..Default::default() }) };
        let render = Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx));
        state.shown.push(Shown { body: boss.clone(), render: render.clone() });
        assert!(!state.take_clipped_additions());
        boss.id = 1;
        boss.mesh = Arc::new(MeshData { min: [-500.; 3], max: [500.; 3], ..Default::default() });
        state.shown.push(Shown { body: boss, render });
        assert!(state.take_clipped_additions(), "the larger root has just become visible");
        assert!(!state.take_clipped_additions(), "a later redraw keeps the person's view");
    }

    #[test]
    fn new_bodies_must_have_every_placed_corner_inside_the_view() {
        let cam = OrbitCamera::default();
        let aspect = 838.0 / 738.0;
        let mut body = SceneBody {
            id: 1, color: [0; 3], matrix: IDENTITY,
            mesh: Arc::new(MeshData { min: [-15.0, -20.0, -15.0], max: [15.0, 20.0, 15.0], ..Default::default() }),
        };
        body.matrix[0][3] = 55.0;
        body.matrix[1][3] = 20.0;
        assert!(body.wholly_inside(&cam, aspect), "the demo cylinder keeps the default camera");
        body.matrix[0][3] = 120.0;
        assert!(!body.wholly_inside(&cam, aspect), "a corner crosses the edge");
        body.matrix[0][3] = 10000.0;
        assert!(!body.wholly_inside(&cam, aspect));
    }

    #[test]
    fn a_handle_outside_the_view_cannot_reach_back_across_the_border() {
        let mut s = State::default();
        s.rect.size = dvec2(800.0, 600.0);
        assert_eq!(s.segment_hit_distance([1.0, 24.0], [-2.0, 20.0], [-2.0, 28.0]), None);
        assert_eq!(s.segment_hit_distance([1.0, 20.0], [-5.0, 20.0], [10.0, 20.0]), Some(0.0));
    }

    #[test]
    fn the_parallel_demo_drags_hit_the_x_handles_and_reach_their_final_snaps() {
        let mut s = State::default();
        s.rect.pos = dvec2(231.0, 41.0);
        s.rect.size = dvec2(838.0, 738.0);
        let start = dvec2(895.0, 465.0);
        let pivot = [55.0, 20.0, 0.0];
        s.tool = Tool::Move;
        assert_eq!(s.handle_at_pivot(start, pivot), Some(Handle::Arrow(0)));
        let (o, d) = s.ray_at(start);
        s.drag = Drag::MoveAxis { axis: 0, pivot, start: line_param_nearest_ray(pivot, axis(0), o, d).unwrap() };
        let mut actions = Vec::new();
        s.pointer_up(start, dvec2(789.0, 433.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::MoveBy { delta }, ViewportAction::DragEnd] if *delta == [-32.0, 0.0, 0.0]));

        let start = dvec2(774.0, 461.0);
        let pivot = [23.0, 20.0, 0.0];
        s.tool = Tool::Rotate;
        assert_eq!(s.handle_at_pivot(start, pivot), Some(Handle::Ring(0)));
        s.drag = Drag::Rotate { axis: 0, pivot, last: s.angle_at(start, 0, pivot).unwrap(), turned: 0.0 };
        actions.clear();
        s.pointer_up(start, dvec2(774.0, 307.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::RotateBy { axis: 0, degrees: 90.0 }, ViewportAction::DragEnd]));
    }
}
