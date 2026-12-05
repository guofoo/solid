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
