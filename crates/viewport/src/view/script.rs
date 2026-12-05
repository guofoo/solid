use super::*;

use super::draw::{arrow_mesh, face_geometry, grid_lines, ring_mesh};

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
