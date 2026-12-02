//! Turning items about world axes.
//!
//! The document stores a rotation as three angles (degrees, about X, then Y, then Z). A drag of a
//! rotate handle turns an item about a world axis, which is not the same as adding to one angle
//! once the item is already turned. So the drag is applied to the rotation as a matrix and the
//! three angles are read back from the result.

pub type M3 = [[f64; 3]; 3];

/// The matrix of a stored rotation, by the engine's own convention.
pub fn matrix_of(rotation: [f64; 3]) -> M3 {
    let m = solid_engine::placement_matrix([0.0; 3], rotation);
    [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]]
}

/// A turn of `degrees` about the world axis `axis` (0 X, 1 Y, 2 Z), counter-clockwise seen from
/// the axis's positive end.
pub fn about_axis(axis: usize, degrees: f64) -> M3 {
    let (s, c) = degrees.to_radians().sin_cos();
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

pub fn mul(a: &M3, b: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub fn apply(m: &M3, v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// The three angles (degrees, X then Y then Z) whose rotation is `m`.
pub fn angles_of(m: &M3) -> [f64; 3] {
    // With X applied first the matrix is Rz * Ry * Rx, whose bottom-left entry is -sin(y).
    let sy = (-m[2][0]).clamp(-1.0, 1.0);
    let (x, y, z);
    if sy.abs() > 1.0 - 1e-12 {
        // Looking straight along the pole, X and Z turn about the same line: give it all to X.
        y = sy.asin();
        z = 0.0;
        x = (-m[1][2]).atan2(m[1][1]);
    } else {
        y = sy.asin();
        x = m[2][1].atan2(m[2][2]);
        z = m[1][0].atan2(m[0][0]);
    }
    [tidy(x.to_degrees()), tidy(y.to_degrees()), tidy(z.to_degrees())]
}

/// Rounds away the noise of the trigonometry, so that a quarter turn reads 90 and not 89.99999999.
fn tidy(degrees: f64) -> f64 {
    let rounded = (degrees * 1e6).round() / 1e6;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &M3, b: &M3) -> bool {
        (0..3).all(|i| (0..3).all(|j| (a[i][j] - b[i][j]).abs() < 1e-6))
    }

    #[test]
    fn the_angles_read_back_from_a_rotation_give_the_same_rotation() {
        let cases = [
            [0.0, 0.0, 0.0],
            [90.0, 0.0, 0.0],
            [0.0, 90.0, 0.0],
            [0.0, 0.0, 90.0],
            [30.0, 45.0, 60.0],
            [-120.0, 10.0, 170.0],
            [15.0, 89.0, -30.0],
            [20.0, 90.0, 40.0],
            [20.0, -90.0, 40.0],
            [200.0, 100.0, -300.0],
        ];
        for angles in cases {
            let m = matrix_of(angles);
            let back = matrix_of(angles_of(&m));
            assert!(close(&m, &back), "angles {angles:?} read back as {:?}", angles_of(&m));
        }
    }

    #[test]
    fn a_quarter_turn_about_a_world_axis_reads_as_ninety_degrees() {
        for axis in 0..3 {
            let turned = mul(&about_axis(axis, 90.0), &matrix_of([0.0; 3]));
            let mut want = [0.0; 3];
            want[axis] = 90.0;
            assert_eq!(angles_of(&turned), want);
        }
    }

    #[test]
    fn turning_about_an_axis_matches_the_engines_own_rotation_about_it() {
        // The engine's rotation by one angle about one axis is the same turn as `about_axis`.
        for axis in 0..3 {
            let mut angles = [0.0; 3];
            angles[axis] = 37.0;
            assert!(close(&matrix_of(angles), &about_axis(axis, 37.0)), "axis {axis}");
        }
    }

    #[test]
    fn a_world_turn_of_a_turned_item_moves_its_own_axes_as_expected() {
        // An item turned 90 about X has its local Y pointing along world Z. A further 90 about
        // world Y swings that to world X.
        let start = matrix_of([90.0, 0.0, 0.0]);
        let local_y = apply(&start, [0.0, 1.0, 0.0]);
        assert!((local_y[2] - 1.0).abs() < 1e-9);
        let turned = mul(&about_axis(1, 90.0), &start);
        let back = matrix_of(angles_of(&turned));
        let y_now = apply(&back, [0.0, 1.0, 0.0]);
        assert!((y_now[0] - 1.0).abs() < 1e-6, "local Y is now {y_now:?}");
    }
}

#[cfg(test)]
#[test]
fn escaping_a_move_or_rotation_restores_every_selected_pose_and_preserves_undo_and_redo() {
    use crate::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_position(a, [3., 5., 8.]);
    app.s.doc.set_rotation(b, [-35., 8., 90.]);
    app.s.doc.add(ShapeKind::Sphere);
    assert!(app.s.doc.undo());
    for id in [a, b] {
        let recipe = app.s.doc.solid_of(id).unwrap();
        app.s.accept_body(id, solid_engine::Engine::build(&mut MeshEngine::new(), &recipe));
    }
    app.s.selection = vec![a, b];
    let original = app.s.doc.items().to_vec();
    let undo = app.s.doc.undo_description();
    let redo = app.s.doc.redo_description();
    for tool in [Tool::Move, Tool::Rotate] {
        app.s.tool = tool;
        app.s.drag_begin();
        if tool == Tool::Move {
            app.drag_move(&mut cx, [10., 2., -3.]);
        } else {
            app.drag_rotate(&mut cx, 2, -45.);
        }
        assert_ne!(app.s.doc.items(), original);
        app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
        }));
        assert_eq!(app.s.doc.items(), original);
        assert!(app.s.drag.is_none());
        assert_eq!(app.s.doc.undo_description(), undo);
        assert_eq!(app.s.doc.redo_description(), redo);
        assert_eq!(app.s.selection, [a, b]);
    }
}
