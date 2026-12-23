//! A bevel can weld a rail to a stock edge in the blend's intersection
//! zone (N-694). This is part of the body's accuracy, independent of the
//! test of a measured rail against Size.
use super::{Body, BrepError, EdgeId, Kernel};
use crate::tess::ChamferSnapshot;
use makepad_csg_brep::mass::integrator::properties::{brep_area, edge_length};
use makepad_csg_brep::topology::brep::p1;
use std::collections::HashSet;

/// The skin swept by welded corners. Keep the stock contribution even
/// when a later operation removes the edges we measured it on.
#[derive(Default, Debug, Clone, Copy)]
pub struct ChamferWeld {
    /// Volume swept on the stocks, including every copy (mm³).
    pub volume: f64,
    /// Area of strips along the old boundaries (mm²).
    pub area: f64,
    /// Largest local displacement, for boundaries on the result (mm).
    pub distance: f64,
}

impl ChamferWeld {
    pub(crate) fn include(&mut self, other: Self) {
        self.volume += other.volume;
        self.area += other.area;
        self.distance = self.distance.max(other.distance);
    }

    pub(crate) fn add_copy(&mut self) {
        self.include(*self);
    }

    pub(crate) fn scale(&mut self, scale: [f64; 3]) {
        let mut factors = scale.map(f64::abs);
        factors.sort_by(f64::total_cmp);
        self.distance *= factors[2];
        self.area *= factors[1] * factors[2];
        self.volume *= factors.iter().product::<f64>();
    }
}

pub(super) fn measure(
    k: &Kernel,
    stock: &mut Body,
    result: &Body,
    edges: &[EdgeId],
    size: f64,
    snap: &ChamferSnapshot,
    surviving: &HashSet<usize>,
) -> Result<ChamferWeld, BrepError> {
    // A single end can weld even when both rails were measured. Compare
    // uncut corners to the nearest final vertex, ignoring roundoff. The
    // selected edge's own ends are supposed to be cut away.
    let mut removed = HashSet::new();
    let mut rail_zone = 0.0_f64;
    let mut distance = 0.0_f64;
    for (&edge, target) in edges.iter().zip(&snap.targets) {
        removed.extend(target.v_start);
        removed.extend(target.v_end);
        let zone = 4. * stock.edge(edge)?.tolerance;
        rail_zone = rail_zone.max(zone);
        // A consumed side can leave the old vertex fixed and move the
        // rail instead. Measure only that side of this edge.
        for (index, face) in [(target.f1_idx, target.f1_id), (target.f2_idx, target.f2_id)] {
            if surviving.contains(&index) {
                continue;
            }
            if let Some(width) = crate::query::width_on(k, stock, edges, Some((edge, face)))? {
                let gap = (size - width).abs();
                let rounding = 32. * f64::EPSILON * width.max(size);
                if gap > rounding && gap <= zone + stock.tolerance() + rounding {
                    distance = distance.max(gap + rounding);
                }
            }
        }
    }
    let vertices = p1::vertices(result, None)?;
    for id in p1::vertices(stock, None)? {
        if removed.contains(&id) {
            continue;
        }
        let old = stock.vertex(id)?;
        let p = old.point;
        if result.vertex(id).is_ok_and(|v| v.point == p) {
            continue;
        }
        let mut gap = f64::INFINITY;
        for &new in &vertices {
            gap = gap.min(p.distance(result.vertex(new)?.point));
        }
        // edge_solutions uses the rail's four zones plus the boundary's.
        let rounding = 8. * f64::EPSILON * p.max_dimension().max(1.);
        if gap > rounding && gap <= rail_zone + old.tolerance + rounding {
            distance = distance.max(gap + rounding);
        }
    }
    if distance == 0. {
        return Ok(ChamferWeld::default());
    }

    // Charge the entire skin once at the largest displacement. For area,
    // each old edge bounds two faces. Allow both ends to move as well.
    let volume = distance * brep_area(k, stock, 1e-9)?;
    let mut area = 0.;
    for id in p1::edges(stock, None)? {
        area += 2. * distance * (edge_length(k, stock, id, 1e-9)? + 2. * distance);
    }
    Ok(ChamferWeld { volume, area, distance })
}
