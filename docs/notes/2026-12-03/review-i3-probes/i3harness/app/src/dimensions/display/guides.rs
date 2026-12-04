//! Sketch-plane strokes for driving dimensions. Label placement is independent of these strokes.
use super::{along, cross, dot, length, middle, sub, P2};
use std::f64::consts::TAU;

type Segment = [P2; 2];

fn translated(point: P2, shift: P2) -> P2 {
    [point[0] + shift[0], point[1] + shift[1]]
}

/// Two open arrow wings, meeting exactly at the measured endpoint.
fn arrow(strokes: &mut Vec<Segment>, tip: P2, into_line: P2, size: f64) {
    let base = along(tip, into_line, size);
    let across = [-into_line[1], into_line[0]];
    strokes.extend([[tip, along(base, across, -size * 0.42)], [tip, along(base, across, size * 0.42)]]);
}

pub(super) fn linear([a, b]: Segment, label: P2) -> Vec<Segment> {
    let direction = sub(b, a);
    let span = length(direction);
    if span <= 1e-9 {
        return Vec::new();
    }
    let mid = middle(a, b);
    let mut shift = sub(label, mid);
    // Old distance labels are on the measured midpoint. Leave their anchor alone and
    // offset the dimension line just enough to distinguish it from the witness lines.
    if length(shift) <= 1e-9 {
        let offset = (span * 0.08).clamp(0.7, 2.2);
        shift = along([0.; 2], [-direction[1], direction[0]], offset);
    }
    let [start, end] = [a, b].map(|p| translated(p, shift));
    let mut strokes = vec![[a, start], [b, end], [start, end]];
    let size = (span * 0.15).min(3.0);
    arrow(&mut strokes, start, direction, size);
    arrow(&mut strokes, end, sub(a, b), size);
    strokes
}

pub(super) fn radial(center: P2, label: P2, radius: f64) -> Vec<Segment> {
    let ray = sub(label, center);
    let tip = along(center, ray, radius);
    let size = (radius * 0.35).min(3.0);
    // Put the wings inside the arc so the outside label plate cannot cover them.
    let tail = along(tip, ray, -1.6 * size);
    let mut strokes = vec![[tip, label], [tail, tip]];
    arrow(&mut strokes, tip, sub(center, tip), size);
    strokes
}

pub(super) fn diameter(center: P2, label: P2, value: f64) -> Vec<Segment> {
    let ray = sub(label, center);
    let near = along(center, ray, value * 0.5);
    let far = along(center, ray, -value * 0.5);
    let mut strokes = vec![[far, label]];
    let size = (value * 0.175).min(3.0);
    arrow(&mut strokes, near, sub(center, near), size);
    arrow(&mut strokes, far, ray, size);
    strokes
}

pub(super) fn angular([a, b]: Segment, [c, d]: Segment, label: P2, directed_degrees: Option<f64>) -> Vec<Segment> {
    let u = sub(b, a);
    let v = sub(d, c);
    let (lu, lv) = (length(u), length(v));
    if lu <= 1e-9 || lv <= 1e-9 {
        return Vec::new();
    }
    let u = u.map(|x| x / lu);
    let v = v.map(|x| x / lv);
    let det = cross(u, v);
    let turn = det.atan2(dot(u, v));
    let sweep = directed_degrees.map_or(turn, |degrees| {
        // Full revolutions retrace one circle. Keep its ink and the final partial
        // revolution without allocating strokes proportional to the typed value.
        let visible = if degrees.abs() >= 360. { 360.0_f64.copysign(degrees) + degrees % 360. } else { degrees };
        visible.to_radians()
    });
    if sweep.abs() <= 1e-9 {
        return Vec::new();
    }
    let extent = lu.min(lv);
    let start = u[1].atan2(u[0]);
    let ray = |angle: f64| [angle.cos(), angle.sin()];
    let bisector = ray(start + sweep * 0.5);
    let corner = if directed_degrees.is_none() {
        Some(a)
    } else if det.abs() > 1e-10 {
        Some(along(a, u, cross(sub(c, a), v) / det))
    } else {
        None
    };
    let fallback_radius = (extent * 0.2).clamp(1., 8.);
    let (center, radius) = if let Some(p) = corner.filter(|p| length(sub(label, *p)) <= 2. * extent) {
        // The old text is often close to the corner. Leave room for both arrowheads
        // to read around its plate without moving the text.
        (p, length(sub(label, p)).max((extent * 0.7).min(6.0)))
    } else {
        // Separate lines can meet far off the sketch. Draw their turn near the old
        // label, with the same two directions, without extending them across the view.
        (along(label, bisector, -fallback_radius), fallback_radius)
    };
    let steps = ((sweep.abs() / TAU * 48.).ceil() as usize).max(4);
    let points: Vec<_> = (0..=steps)
        .map(|i| along(center, ray(start + sweep * i as f64 / steps as f64), radius))
        .collect();
    let mut strokes: Vec<_> = points.windows(2).map(|p| [p[0], p[1]]).collect();
    let size = (radius * sweep.abs() * 0.17).min(2.5);
    arrow(&mut strokes, points[0], sub(points[1], points[0]), size);
    arrow(&mut strokes, points[steps], sub(points[steps - 1], points[steps]), size);
    strokes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_length_witnesses_start_at_the_measured_points_and_arrows_end_at_the_dimension_line() {
        let measured = [[0., 0.], [60., 0.]];
        let strokes = linear(measured, [30., -6.]);
        let ends = [[0., -6.], [60., -6.]];
        assert_eq!(&strokes[..3], &[[measured[0], ends[0]], [measured[1], ends[1]], ends]);
        assert_eq!(strokes[3..].iter().map(|s| s[0]).collect::<Vec<_>>(), [ends[0], ends[0], ends[1], ends[1]]);
    }

    #[test]
    fn a_distance_through_its_old_label_offset_has_two_nonzero_witnesses_and_parallel_strokes() {
        let measured = [[15., 15.], [0., 15.]];
        let strokes = linear(measured, [7.5, 15.]);
        for (witness, point) in strokes[..2].iter().zip(measured) {
            assert_eq!(witness[0], point);
            assert_ne!(witness[0], witness[1]);
        }
        assert_eq!(sub(strokes[2][1], strokes[2][0]), [-15., 0.]);
    }

    #[test]
    fn the_radius_leader_and_its_arrow_meet_at_the_arc() {
        let strokes = radial([1., 2.], [9., 2.], 5.);
        assert_eq!(strokes[0], [[6., 2.], [9., 2.]]);
        assert_eq!(strokes[1][1], [6., 2.]);
        for wing in &strokes[2..] {
            assert_eq!(wing[0], [6., 2.]);
            assert!(wing[1][0] < wing[0][0]);
        }
    }

    #[test]
    fn an_angle_arc_meets_both_rays_and_the_arrows_follow_the_arc() {
        let strokes = angular([[0., 0.], [10., 0.]], [[0., 0.], [0., 10.]], [3., 3.], None);
        let count = strokes.len();
        let [first, last] = [strokes[0][0], strokes[count - 5][1]];
        assert!(first[0] > 0. && first[1].abs() < 1e-10);
        assert!(last[0].abs() < 1e-10 && last[1] > 0.);
        assert!((length(first) - length(last)).abs() < 1e-10);
        assert_eq!(strokes[count - 4][0], first);
        assert_eq!(strokes[count - 2][0], last);
        assert!(strokes[count - 4][1][1] > first[1]);
        assert!(strokes[count - 2][1][0] > last[0]);
    }

    #[test]
    fn the_arc_for_two_separate_directed_lines_can_show_a_reflex_turn() {
        let arc = angular([[0., 0.], [10., 0.]], [[2., 3.], [2., -7.]], [2., 1.], Some(270.));
        assert!(arc.len() > 24 + 4);
    }
}

#[cfg(test)]
#[test]
fn multiple_directed_turns_share_the_same_circle_and_finish_at_the_stored_angle() {
    for degrees in [360., -360., 3690., -3690.] {
        let strokes = angular([[0.,0.],[10.,0.]], [[0.,0.],[0.,10.]], [3.,3.], Some(degrees));
        assert!((52..=100).contains(&strokes.len()), "{degrees}: {} strokes", strokes.len());
        let radius = length(strokes[0][0]);
        let angle = degrees.to_radians();
        let end = strokes[strokes.len()-5][1];
        assert!(length(sub(end, [radius*angle.cos(), radius*angle.sin()])) < 1e-8);
    }
}
