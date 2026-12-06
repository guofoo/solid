//! Cross section of the union of overlapping, coextensive cylindrical cutters.
//! Construct the exposed arcs before extrusion. A solid Boolean of nearly coincident
//! cylinders can otherwise replace two distinct supporting surfaces with one.
use super::RoundCutter;
use crate::display::{dot, sub};
use crate::{BuildError, P2, P3};
use makepad_csg_graph::{Seg, Shape, Sketch};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, TAU};

pub(crate) struct ParallelProfile {
    pub sketch: Sketch,
    pub center: P3,
    pub rotation: P3,
    pub height: f64,
    /// The drill whose arc made each extruded side.
    pub sides: Vec<usize>,
    pub shortest_edge: f64,
}

// A crossing belongs to both circles. Its key and position are computed in the
// same order on both, so the path closes without welding nearby endpoints.
type Vertex = (usize, usize, bool);

#[derive(Clone, Copy)]
struct Crossing {
    key: Vertex,
    point: P2,
    angle: f64,
    entering: bool,
}

pub(crate) fn profile(
    parts: &[RoundCutter],
    stop: &dyn Fn() -> bool,
) -> Result<Option<ParallelProfile>, BuildError> {
    if parts.len() < 2 {
        return Ok(None);
    }
    let first = &parts[0];
    let radius = first.top;
    let rotation = first.rotation();
    let matrix = crate::placement_matrix([0.; 3], rotation);
    let u = matrix.map(|row| row[0]);
    let v = matrix.map(|row| -row[2]);
    let mut centers = Vec::with_capacity(parts.len());
    for part in parts {
        let delta = sub(part.center, first.center);
        if part.normal != first.normal
            || part.height != first.height
            || part.top != radius
            || part.bottom != radius
            || dot(delta, first.normal).abs()
                > crate::hole_copies::plane_tolerance(part.center, first.center, first.normal)
        {
            return Ok(None);
        }
        centers.push([dot(delta, u), dot(delta, v)]);
    }

    let Some(section) = section(&centers, radius, stop)? else { return Ok(None) };
    if !section.overlapping {
        return Ok(None);
    }
    Ok(Some(ParallelProfile {
        sketch: Sketch::new(section.shapes),
        center: first.center,
        rotation,
        height: first.height,
        sides: section.sides,
        shortest_edge: section.shortest_edge,
    }))
}

struct Section {
    shapes: Vec<Shape>,
    sides: Vec<usize>,
    overlapping: bool,
    shortest_edge: f64,
    disk_units: f64,
    correction: f64,
}

/// Area added by the last circle to the others, all expressed in a local frame.
pub(crate) fn added_area(centers: &[P2], radius: f64, stop: &dyn Fn() -> bool) -> Option<f64> {
    let earlier = section(&centers[..centers.len() - 1], radius, stop).ok()??;
    let all = section(centers, radius, stop).ok()??;
    Some(
        ((all.disk_units - earlier.disk_units) * std::f64::consts::PI * radius.powi(2)
            + (all.correction - earlier.correction))
            .max(0.),
    )
}

fn section(centers: &[P2], radius: f64, stop: &dyn Fn() -> bool) -> Result<Option<Section>, BuildError> {
    // Only neighbours within one diameter in x can cover this circle.
    let mut order: Vec<_> = (0..centers.len()).collect();
    order.sort_by(|&a, &b| centers[a][0].total_cmp(&centers[b][0]));
    let mut boundary = BTreeMap::new();
    let mut shapes = Vec::new();
    let mut sides = Vec::new();
    let mut shortest_edge = f64::INFINITY;
    let mut turning = 0.;
    let mut correction = 0.;
    for (i, &center) in centers.iter().enumerate() {
        crate::mesh_engine::check_cancelled(stop)?;
        let mut crossings = Vec::new();
        let mut covered = 0;
        let lo = order.partition_point(|&j| centers[j][0] < center[0] - 2. * radius);
        let hi = order.partition_point(|&j| centers[j][0] <= center[0] + 2. * radius);
        for &j in &order[lo..hi] {
            if i == j {
                continue;
            }
            let (a, b) = (i.min(j), i.max(j));
            let ([ax, ay], [bx, by]) = (centers[a], centers[b]);
            let (dx, dy) = (bx - ax, by - ay);
            let distance = dx.hypot(dy);
            if distance > 2. * radius {
                continue;
            }
            // Tangent circles touch at a non-manifold vertex. A pair on the
            // same axis has no two crossings. Use the ordinary solid operation.
            if distance == 0. || distance == 2. * radius {
                return Ok(None);
            }
            let half = distance / 2.;
            let rise = ((radius - half) * (radius + half)).sqrt();
            let mut pair = [false, true].map(|positive| {
                let h = if positive { rise } else { -rise };
                let point = [ax + dx / 2. - h * (dy / distance), ay + dy / 2. + h * (dx / distance)];
                Crossing {
                    key: (a, b, positive),
                    point,
                    angle: (point[1] - center[1]).atan2(point[0] - center[0]).rem_euclid(TAU),
                    entering: positive == (i == b),
                }
            });
            if !pair[0].entering {
                pair.swap(0, 1);
            }
            // A covered interval that crosses angle zero is already open at zero.
            if pair[0].angle > pair[1].angle {
                covered += 1;
            }
            crossings.extend(pair);
        }
        if crossings.is_empty() {
            turning += TAU;
            shapes.push(Shape::Circle { center, r: radius });
            sides.push(i);
            continue;
        }
        crossings.sort_by(|a, b| a.angle.total_cmp(&b.angle));
        for n in 0..crossings.len() {
            let start = crossings[n];
            let end = crossings[(n + 1) % crossings.len()];
            covered += if start.entering { 1 } else { -1 };
            if covered != 0 {
                continue;
            }
            let sweep = (end.angle - start.angle).rem_euclid(TAU);
            if sweep == 0. {
                continue;
            }
            // Green's integral around an exposed arc is half of
            // r²*sweep + center cross (end-start). Separate complete turns
            // before subtracting areas: a small crescent must retain its
            // digits even when a full disk is billions of square millimetres.
            // The tangent turns clockwise at this crossing by 2 asin(d/2r).
            let (a, b, _) = start.key;
            let across = (centers[b][0] - centers[a][0]).hypot(centers[b][1] - centers[a][1]);
            let corner = 2. * (across / (2. * radius)).asin();
            turning += sweep - corner;
            correction += (radius * radius * corner + center[0] * (end.point[1] - start.point[1])
                - center[1] * (end.point[0] - start.point[0]))
                / 2.;
            shortest_edge = shortest_edge.min(sweep * radius);
            let segment = if sweep < FRAC_PI_2 {
                // The sagitta of a short arc can be smaller than a coordinate's
                // last bit. Its known radius still defines its circle.
                Seg::ArcRadius { to: end.point, r: radius, large: false }
            } else {
                let (s, c) = (start.angle + sweep / 2.).sin_cos();
                Seg::ArcThrough { through: [center[0] + radius * c, center[1] + radius * s], to: end.point }
            };
            boundary.insert(start.key, (start.point, end.key, segment, i));
        }
    }
    let overlapping = !boundary.is_empty();
    while let Some((&first, &(start, ..))) = boundary.first_key_value() {
        let mut segs = Vec::new();
        let mut next = first;
        loop {
            let Some((_, end, segment, drill)) = boundary.remove(&next) else { return Ok(None) };
            segs.push(segment);
            sides.push(drill);
            if end == first {
                break;
            }
            next = end;
        }
        shapes.push(Shape::Path { start, segs });
    }
    Ok(Some(Section {
        shapes,
        sides,
        overlapping,
        shortest_edge,
        disk_units: (turning / TAU).round(),
        correction,
    }))
}
