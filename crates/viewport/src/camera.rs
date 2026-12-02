//! The orbit camera: it circles a target point. All lengths are millimetres, Y is up.

use crate::math::*;

/// The named views of the toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardView {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    Isometric,
}

#[derive(Clone, Debug)]
pub struct OrbitCamera {
    /// The point the camera looks at and turns about.
    pub target: V3,
    /// Around the vertical axis, radians. Zero looks from +Z towards the target.
    pub yaw: f64,
    /// Above (positive) or below the horizon, radians.
    pub pitch: f64,
    /// From the target, millimetres.
    pub distance: f64,
    /// Vertical field of view, degrees.
    pub fov_y: f64,
    parallel_depth: Option<f64>,
}

const PITCH_LIMIT: f64 = std::f64::consts::FRAC_PI_2;

// Keep far * near representable in the GPU's f32 perspective matrix.
fn view_scale(scale: f64) -> f64 { scale.clamp(1., 1e18) }

impl Default for OrbitCamera {
    fn default() -> Self {
        OrbitCamera { target: [0.0, 15.0, 0.0], yaw: 0.6, pitch: 0.45, distance: 320.0, fov_y: 32.0, parallel_depth: Some(320.0) }
    }
}

impl OrbitCamera {
    pub fn eye(&self) -> V3 {
        sub(self.target, scale(self.basis().2, self.distance))
    }

    /// The camera's right, up and forward directions, including at either pole.
    pub fn basis(&self) -> (V3, V3, V3) {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let cp = if self.pitch.abs() == PITCH_LIMIT { 0.0 } else { cp };
        ([cy, 0.0, -sy], [-sp * sy, cp, -sp * cy], [-cp * sy, -sp, -cp * cy])
    }

    /// The nearest and farthest distances the depth buffer covers.
    ///
    /// The projection is the OpenGL one, and on Metal only the far half of its depth range is
    /// drawn: nothing nearer than about twice the near distance shows. The handles are drawn at
    /// 6% of their true distance (see the body shader), which this keeps visible.
    pub fn clip_planes(&self) -> (f64, f64) {
        (self.distance * 0.02, self.distance * 40.0 + 2000.0)
    }

    pub(crate) fn drawable_depths(&self) -> (f64, f64) {
        let (near, far) = self.clip_planes();
        if self.parallel_depth.is_some() {
            return (near, far);
        }
        // Metal clips at z_clip = 0 for this OpenGL projection.
        (2.0 * near * far / (near + far), far)
    }

    pub(crate) fn draws_depth(&self, depth: f64) -> bool {
        let (near, far) = self.drawable_depths();
        (near..=far).contains(&depth)
    }

    fn tan_half(&self) -> f64 {
        (self.fov_y.to_radians() * 0.5).tan()
    }

    /// Match the perspective magnification at the plane through `point` facing the camera.
    pub(crate) fn align_parallel_scale(&mut self, point: V3) {
        let depth = dot(sub(point, self.eye()), self.basis().2);
        self.parallel_depth = Some(view_scale(if depth > self.clip_planes().0 { depth } else { self.distance }));
    }

    pub(crate) fn perspective(&self) -> bool {
        self.parallel_depth.is_none()
    }

    pub(crate) fn toggle_perspective(&mut self) -> bool {
        if let Some(depth) = self.parallel_depth.take() {
            self.distance = depth;
        } else {
            self.parallel_depth = Some(view_scale(self.distance));
        }
        self.perspective()
    }

    pub(crate) fn parallel_half_height(&self) -> Option<f64> {
        self.parallel_depth.map(|depth| depth * self.tan_half())
    }

    /// The ray through a point of the view. `nx` and `ny` run from -1 to 1, with +y up.
    pub fn ray(&self, nx: f64, ny: f64, aspect: f64) -> (V3, V3) {
        let (right, up, forward) = self.basis();
        if let Some(h) = self.parallel_half_height() {
            let offset = add(scale(right, nx * h * aspect), scale(up, ny * h));
            return (add(self.eye(), offset), forward);
        }
        let t = self.tan_half();
        let d = add(forward, add(scale(right, nx * t * aspect), scale(up, ny * t)));
        (self.eye(), normalize(d))
    }

    /// Where a world point lands in the view (-1 to 1 on both axes, +y up), and its distance in
    /// front of the eye. None when it is behind the near plane.
    pub fn project(&self, p: V3, aspect: f64) -> Option<([f64; 2], f64)> {
        let (right, up, forward) = self.basis();
        let v = sub(p, self.eye());
        let depth = dot(v, forward);
        if depth <= self.clip_planes().0 {
            return None;
        }
        let h = self.parallel_depth.unwrap_or(depth) * self.tan_half();
        Some(([dot(v, right) / (h * aspect), dot(v, up) / h], depth))
    }

    /// World length that one layout point covers at `depth` in front of the eye, in a view
    /// `height` points tall.
    pub fn units_per_point(&self, depth: f64, height: f64) -> f64 {
        2.0 * self.parallel_depth.unwrap_or(depth) * self.tan_half() / height.max(1.0)
    }

    pub fn orbit(&mut self, dx: f64, dy: f64) {
        self.yaw -= dx * 0.008;
        self.pitch = (self.pitch + dy * 0.008).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    /// Slides the target so that the scene follows the pointer. `dx`, `dy` in layout points.
    pub fn pan(&mut self, dx: f64, dy: f64, height: f64) {
        let (right, up, _) = self.basis();
        let k = self.units_per_point(self.distance, height);
        self.target = add(self.target, add(scale(right, -dx * k), scale(up, dy * k)));
    }

    pub fn zoom(&mut self, factor: f64) {
        let scale = self.parallel_depth.as_mut().unwrap_or(&mut self.distance);
        *scale = view_scale(*scale * factor);
    }

    /// Keep the point at the given depth under the pointer as the model scale changes.
    pub(crate) fn zoom_at(&mut self, factor: f64, dx: f64, dy: f64, height: f64, depth: f64) {
        let old_distance = self.distance;
        let before = self.units_per_point(depth, height);
        self.zoom(factor);
        // Parallel magnification changes the view volume's width and height.
        // Keep the same eye and depth range throughout the wheel gesture.
        let after = self.units_per_point(depth + (self.distance - old_distance), height);
        let change = before - after;
        let (right, up, _) = self.basis();
        self.target = add(self.target, add(scale(right, dx * change), scale(up, -dy * change)));
    }

    /// Frames the box with these corners.
    pub fn fit(&mut self, min: V3, max: V3, aspect: f64) {
        let centre = scale(add(min, max), 0.5);
        let radius = (length(sub(max, min)) * 0.5).max(1.0);
        // The narrower of the two half angles decides the distance.
        let half_v = self.fov_y.to_radians() * 0.5;
        let half_h = (half_v.tan() * aspect).atan();
        self.target = centre;
        self.distance = view_scale(radius / half_v.min(half_h).sin() * 1.08);
        if let Some(depth) = &mut self.parallel_depth {
            *depth = self.distance;
        }
    }

    pub fn set_standard(&mut self, view: StandardView) {
        let quarter = std::f64::consts::FRAC_PI_2;
        let (yaw, pitch) = match view {
            StandardView::Front => (0.0, 0.0),
            StandardView::Back => (2.0 * quarter, 0.0),
            StandardView::Right => (quarter, 0.0),
            StandardView::Left => (-quarter, 0.0),
            StandardView::Top => (0.0, PITCH_LIMIT),
            StandardView::Bottom => (0.0, -PITCH_LIMIT),
            StandardView::Isometric => (quarter * 0.5, 0.6155),
        };
        self.yaw = yaw;
        self.pitch = pitch;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_elevations_and_orbit_project_different_depths_to_the_same_location() {
        let mut cam = OrbitCamera::default();
        for view in [StandardView::Front, StandardView::Back, StandardView::Top, StandardView::Bottom,
            StandardView::Left, StandardView::Right, StandardView::Isometric] {
            cam.set_standard(view);
            for (dx, dy) in [(0., 0.), (36., 22.)] {
                cam.orbit(dx, dy);
                let (right, up, forward) = cam.basis();
                let front = add(cam.target, add(scale(right, 24.), scale(up, 9.)));
                let back = add(front, scale(forward, 50.));
                let xy = |p| cam.project(p, 1.4).unwrap().0;
                assert!(xy(front).into_iter().zip(xy(back)).all(|(a, b)| (a - b).abs() < 1e-12));
            }
        }
    }

    #[test]
    fn toggling_and_zooming_keep_the_point_on_the_target_plane_under_the_pointer() {
        let mut cam = OrbitCamera::default();
        let (right, up, forward) = cam.basis();
        let p = add(cam.target, add(scale(right, 40.), scale(up, 25.)));
        let aspect = 1.4;
        let height = 660.;
        let xy = cam.project(p, aspect).unwrap().0;
        for perspective in [false, true, false] {
            assert_eq!(cam.perspective(), perspective);
            for factor in [0.1, 2.0, 5.0] {
                let distance = cam.distance;
                cam.zoom_at(factor, xy[0] * height * aspect / 2., -xy[1] * height / 2., height, distance);
                if !perspective { assert_eq!(cam.distance, distance); }
                let (actual, _) = cam.project(p, aspect).unwrap();
                assert!(xy.into_iter().zip(actual).all(|(a, b)| (a - b).abs() < 1e-12));
            }
            cam.toggle_perspective();
        }
        let farther = add(p, scale(forward, 50.));
        assert_ne!(cam.project(p, aspect).unwrap().0, cam.project(farther, aspect).unwrap().0);
    }

    #[test]
    fn a_projected_point_is_on_the_ray_through_where_it_lands() {
        let cam = OrbitCamera::default();
        let aspect = 1.6;
        let p = [12.0, 30.0, -8.0];
        let (ndc, depth) = cam.project(p, aspect).unwrap();
        let (o, d) = cam.ray(ndc[0], ndc[1], aspect);
        // The point lies on the ray: its offset from the eye is parallel to the direction.
        let v = sub(p, o);
        let along = dot(v, d);
        let off = length(sub(v, scale(d, along)));
        assert!(off < 1e-9, "off the ray by {off}");
        assert!(depth > 0.0);
    }

    #[test]
    fn each_pair_of_standard_views_looks_from_opposite_sides() {
        let mut camera = OrbitCamera::default();
        for (a, b) in [
            (StandardView::Front, StandardView::Back),
            (StandardView::Top, StandardView::Bottom),
            (StandardView::Right, StandardView::Left),
        ] {
            camera.set_standard(a);
            let first = sub(camera.eye(), camera.target);
            camera.set_standard(b);
            let second = sub(camera.eye(), camera.target);
            assert!(length(add(first, second)) < 1e-12);
        }
    }

    #[test]
    fn the_target_projects_to_the_centre_of_the_view() {
        let mut cam = OrbitCamera::default();
        for view in [StandardView::Front, StandardView::Top, StandardView::Isometric, StandardView::Left] {
            cam.set_standard(view);
            let (ndc, depth) = cam.project(cam.target, 1.3).unwrap();
            assert!(ndc[0].abs() < 1e-9 && ndc[1].abs() < 1e-9);
            assert!((depth - cam.distance).abs() < 1e-9);
        }
    }

    #[test]
    fn a_fitted_box_is_wholly_inside_the_view() {
        let mut cam = OrbitCamera::default();
        let (min, max) = ([-40.0, 0.0, -10.0], [90.0, 55.0, 30.0]);
        for aspect in [0.6, 1.0, 2.2] {
            cam.fit(min, max, aspect);
            for i in 0..8 {
                let c = [
                    if i & 1 == 0 { min[0] } else { max[0] },
                    if i & 2 == 0 { min[1] } else { max[1] },
                    if i & 4 == 0 { min[2] } else { max[2] },
                ];
                let (ndc, _) = cam.project(c, aspect).unwrap();
                assert!(ndc[0].abs() <= 1.0 && ndc[1].abs() <= 1.0, "corner outside at aspect {aspect}: {ndc:?}");
            }
        }
    }

    #[test]
    fn panning_moves_the_target_across_the_view_not_towards_it() {
        let mut cam = OrbitCamera::default();
        let before = cam.target;
        let (_, _, forward) = cam.basis();
        cam.pan(25.0, -10.0, 600.0);
        let moved = sub(cam.target, before);
        assert!(length(moved) > 0.0);
        assert!(dot(moved, forward).abs() < 1e-9);
    }

    #[test]
    fn picks_obey_the_rendered_near_and_far_depths() {
        let mut cam = OrbitCamera::default();
        let (near, far) = cam.clip_planes();
        assert!(cam.draws_depth(near));
        assert!(!cam.draws_depth(far + 1.0));
        cam.toggle_perspective();
        let (near, far) = cam.clip_planes();
        assert!(!cam.draws_depth(1.5 * near));
        assert!(cam.draws_depth(2.0 * near));
        assert!(!cam.draws_depth(far + 1.0));
    }

    #[test]
    fn the_pole_views_are_vertical_and_keep_an_orthonormal_frame_while_orbiting() {
        let mut c = OrbitCamera::default();
        for (view, side) in [(StandardView::Top, 1.0), (StandardView::Bottom, -1.0)] {
            c.set_standard(view);
            c.orbit(43.0, side * 1000.0);
            assert_eq!(c.pitch, side * std::f64::consts::FRAC_PI_2);
            let (right, up, forward) = c.basis();
            assert_eq!(forward, [0.0, -side, 0.0]);
            assert!((length(right) - 1.0).abs() < 1e-12);
            assert!((length(up) - 1.0).abs() < 1e-12);
            assert!(dot(right, up).abs() < 1e-12);
            assert_eq!(c.project(add(c.target, [0.0, 20.0, 0.0]), 1.3).unwrap().0, [0.0; 2]);
            c.orbit(0.0, -side * 10.0);
            assert!(c.pitch.abs() < std::f64::consts::FRAC_PI_2);
        }
    }

    #[test]
    fn fit_frames_distant_additions() {
        let mut cam = OrbitCamera::default();
        cam.fit([0.0; 3], [1e6, 10.0, 10.0], 1.0);
        for p in [[0.0; 3], [1e6, 10.0, 10.0]] {
            let (xy, depth) = cam.project(p, 1.0).unwrap();
            assert!(cam.draws_depth(depth) && xy.iter().all(|v| v.abs() <= 1.0));
        }
    }

    #[test]
    fn first_wheel_step_after_fitting_distant_parts_has_the_requested_scale_and_sign() {
        for perspective in [false,true] {
            for separation in [1e6, -1e6] {
                let mut cam = OrbitCamera::default();
                if perspective { cam.toggle_perspective(); }
                cam.set_standard(StandardView::Front);
                cam.fit([0.;3], [separation,10.,10.], 1.);
                let p = [separation,0.,0.];
                let first = cam.project(p,1.).unwrap().0[0];
                for factor in [1.05, 1./1.05, 0.95] {
                    let before = cam.project(p,1.).unwrap().0[0];
                    cam.zoom_at(factor,0.,0.,600.,cam.distance);
                    let after = cam.project(p,1.).unwrap().0[0];
                    assert!((before/after-factor).abs() < 1e-5, "{perspective} {separation} {factor}: {before} => {after}");
                }
                assert!(cam.project(p,1.).unwrap().0[0].abs() > first.abs());
            }
        }
    }

}
