use makepad_csg_math::Vec3d;
use makepad_csg_mesh::{bvh::Bvh, TriMesh};
use crate::{BoolMode, Solid};
use std::collections::HashMap;

/// Measurements of the result of a Boolean operation, in tool order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombinationReport {
    pub unchanged_tool: Option<usize>,
    pub separate_pieces: bool,
    /// At least one individually checked feature copy changes no material.
    pub ineffective_copy: bool,
    /// A cut that leaves its stock in more pieces than it had: how many there are now
    /// (decision N-093). Counted on the result's outward shells, so a cavity is no piece.
    pub split_pieces: Option<usize>,
    /// A repeated cut or boss built as copies of its tool (an Extrude Cut, a Revolve Cut, a
    /// Rib under a pattern or mirror): how many of its tools change material, of how many,
    /// each counted where the tools before it have already acted (`copy_effects`).
    pub copies_cut: Option<(u32, u32)>,
}

impl Solid {
    pub(crate) fn combination(&self) -> Option<(BoolMode, usize)> {
        let mut s = self;
        while let Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } = s {
            s = solid;
        }
        match s {
            Solid::Boolean { mode, tools, .. } if *mode != BoolMode::Intersection => {
                Some((*mode, tools.len()))
            }
            _ => None,
        }
    }
}

impl CombinationReport {
    pub(crate) fn measured(mode: BoolMode, volumes: &[f64], exact: bool) -> Self {
        let same = |a, b| same_volume(a, b, exact);
        let unchanged_tool = if mode == BoolMode::Union {
            volumes.windows(2).position(|v| same(v[0], v[1]))
        } else {
            same(volumes[0], *volumes.last().unwrap()).then_some(0)
        };
        Self {
            unchanged_tool,
            separate_pieces: false,
            ineffective_copy: false,
            split_pieces: None,
            copies_cut: None,
        }
    }
}

/// The least change a cut is counted for (mm3): half the 0.001 mm3 the window shows.
pub(crate) const COUNTED_MM3: f64 = 5e-4;

pub(crate) fn same_volume(a: f64, b: f64, exact: bool) -> bool {
    let scale = a.abs().max(b.abs());
    let rounding = 128. * f64::EPSILON * scale;
    // The B-rep volume integral may be asked for a relative accuracy of 1e-9, so
    // splitting the same surfaces can move it by that much. Accept that noise only
    // below half the 0.001 mm3 the window shows: a real 10 mm3 pocket in a large
    // block is still a change, while a cut in air beside a rounded shell is not.
    let integral = if exact { (1e-9 * scale).min(COUNTED_MM3) } else { 0. };
    (a - b).abs() <= rounding.max(integral)
}

pub(crate) fn ineffective_copy<T>(
    solid: &Solid, mut stock: T, mut volume: f64, exact: bool, mut apply: impl FnMut(T, &Solid) -> Option<(T, f64)>,
) -> bool {
    for (tool, is_copy) in solid.feature_copy_tools() {
        let Some((result, next)) = apply(stock, &tool) else { return false; };
        if is_copy && same_volume(volume, next, exact) { return true; }
        stock = result;
        volume = next;
    }
    false
}

/// [`ineffective_copy`] from each tool's own effect, in tool order: the volume it removes
/// (`Difference`) or adds (`Union`) where the tools before it have already acted. The same
/// test as applying the tools one by one to the whole part, without integrating the part
/// once per tool.
pub(crate) fn ineffective_by_effects(
    solid: &Solid, mode: BoolMode, mut volume: f64, effects: &[f64],
) -> bool {
    for ((_, is_copy), effect) in solid.feature_copy_tools().zip(effects) {
        let next = if mode == BoolMode::Union { volume + effect } else { volume - effect };
        if is_copy && same_volume(volume, next, true) { return true; }
        volume = next;
    }
    false
}

/// How many of a repeat's tools change material, of how many, from each tool's own effect
/// in tool order (the same test as [`ineffective_by_effects`]).
pub(crate) fn copies_cut(solid: &Solid, mode: BoolMode, mut volume: f64, effects: &[f64]) -> (u32, u32) {
    let (mut cut, mut of) = (0, 0);
    for (_, effect) in solid.feature_copy_tools().zip(effects) {
        let next = if mode == BoolMode::Union { volume + effect } else { volume - effect };
        of += 1;
        if !same_volume(volume, next, true) { cut += 1; }
        volume = next;
    }
    (cut, of)
}

/// Two boxes that may share a point, with `margin` to spare (mm).
pub(crate) fn boxes_meet(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3]), margin: f64) -> bool {
    (0..3).all(|i| a.0[i] - margin <= b.1[i] && b.0[i] - margin <= a.1[i])
}

/// Each copy belongs to one or more connected pieces of the finished union. A copy is
/// loose wherever its piece contains no stock, including when other copies joined stock
/// islands. Copies touching through another copy share its piece regardless of tool order.
pub(crate) fn loose_copies(
    solid: &Solid, result: &TriMesh, stock: impl FnOnce() -> Result<std::sync::Arc<TriMesh>, crate::BuildError>,
    mut copy_mesh: impl FnMut(&Solid) -> Result<std::sync::Arc<TriMesh>, crate::BuildError>,
) -> Result<bool, crate::BuildError> {
    let mut result_shells = outward_shells(result);
    if result_shells.len() < 2 { return Ok(false); }

    // A loose boss can sit inside an enclosed cavity. Its outer shell is nested
    // inside the stock's outer shell; the smallest enclosing shell owns the point.
    result_shells.sort_by(|a, b| a.volume.total_cmp(&b.volume));
    let shells: Vec<_> = result_shells.iter().map(|s| s.surface(result)).collect();
    let containing_piece = |point| {
        let mut nearest = (0, f64::INFINITY);
        for (i, shell) in shells.iter().enumerate() {
            let distance = shell.signed_distance(point);
            if distance <= 0. {
                nearest.0 = i;
                break;
            }
            // The same curved face can be tessellated differently after a union.
            if distance < nearest.1 { nearest = (i, distance); }
        }
        nearest.0
    };
    let mut has_stock = vec![false; shells.len()];
    let stock = stock()?;
    let stock_surface = Bvh::build(&stock);
    for shell in outward_shells(&stock) {
        has_stock[containing_piece(shell.material_point(&stock, &stock_surface))] = true;
    }
    for (copy, _) in solid.feature_copy_tools() {
        let mesh = match copy_mesh(&copy) {
            Ok(mesh) => mesh,
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => return Err(e),
            // A nested repeat need not be buildable as a standalone fused tool. Union
            // only adds material: every result island without stock is made of copies.
            Err(_) => return Ok(has_stock.contains(&false)),
        };
        let surface = Bvh::build(&mesh);
        for shell in outward_shells(&mesh) {
            let piece = containing_piece(shell.material_point(&mesh, &surface));
            if !has_stock[piece] { return Ok(true); }
        }
    }
    Ok(false)
}

struct OuterShell {
    volume: f64,
    triangles: Vec<usize>,
}

impl OuterShell {
    fn surface(&self, mesh: &TriMesh) -> Bvh {
        let mut shell = TriMesh::new();
        for &i in &self.triangles {
            let triangle = mesh.triangles[i].map(|v| shell.add_vertex(mesh.vertices[v as usize]));
            shell.triangles.push(triangle);
        }
        Bvh::build(&shell)
    }

    /// Pick material inside the stock, including thin hollow stock. Starting on
    /// a broad face, go halfway to the first boundary along its inward normal.
    fn material_point(&self, mesh: &TriMesh, surface: &Bvh) -> Vec3d {
        let i = *self.triangles.iter().max_by(|&&i, &&j|
            mesh.triangle_area(i).total_cmp(&mesh.triangle_area(j))).unwrap();
        let [a, b, c] = mesh.triangles[i].map(|v| mesh.vertices[v as usize]);
        let face = a + ((b - a) + (c - a)) / 3.;
        let inward = (c - a).cross(b - a).normalize();
        match surface.ray(face, inward, f64::INFINITY, Some(i as u32)) {
            Some((thickness, _)) => face + inward * (thickness / 2.),
            None => face,
        }
    }
}

/// How many pieces that do not touch a cut leaves where its stock had fewer, if it does.
pub(crate) fn split_pieces(result: &TriMesh, stock: impl FnOnce() -> Result<std::sync::Arc<TriMesh>, crate::BuildError>)
    -> Result<Option<usize>, crate::BuildError> {
    let after = outward_shells(result).len();
    if after < 2 { return Ok(None); }
    let before = outward_shells(&*stock()?).len();
    Ok((after > before).then_some(after))
}

// Weld the seams below modelling precision and keep only outward shells.
// Inner cavity shells have negative signed volume.
fn outward_shells(mesh: &TriMesh) -> Vec<OuterShell> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    if mesh.triangles.is_empty() { return Vec::new(); }
    let bounds = mesh.bounding_box();
    let span = bounds.max - bounds.min;
    let tolerance = span.x.max(span.y).max(span.z) * 1e-12;
    let mut points = HashMap::new();
    let mut parent = Vec::new();
    let ids: Vec<_> = mesh.vertices.iter().map(|p| {
        let d = (*p - bounds.min) / tolerance;
        let key = [d.x, d.y, d.z].map(|v| v.round() as i64);
        *points.entry(key).or_insert_with(|| {
            let i = parent.len();
            parent.push(i);
            i
        })
    }).collect();
    for t in &mesh.triangles {
        let a = root(&mut parent, ids[t[0] as usize]);
        for &i in &t[1..] {
            let b = root(&mut parent, ids[i as usize]);
            parent[b] = a;
        }
    }
    let mut shells = HashMap::new();
    for (i, t) in mesh.triangles.iter().enumerate() {
        let r = root(&mut parent, ids[t[0] as usize]);
        let [a, b, c] = t.map(|v| mesh.vertices[v as usize]);
        let (origin, shell) = shells.entry(r).or_insert_with(|| (a, OuterShell { volume: 0., triangles: Vec::new() }));
        shell.volume += (a - *origin).dot((b - *origin).cross(c - *origin)) / 6.;
        shell.triangles.push(i);
    }
    shells.into_values().filter_map(|(_, shell)| (shell.volume > 0.).then_some(shell)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_combination_uses_the_accuracy_of_the_volume_integral() {
        let stock = 79025.07665188947;
        let unchanged = 79025.07665166676;
        assert!(same_volume(stock, unchanged, true));
        assert!(!same_volume(stock, unchanged, false));
        assert!(!same_volume(stock, stock - 0.001, true));
        assert!(!same_volume(stock, stock + 0.001, true));
        // A 1 mm square pocket 10 deep in a 4 m cube is within 1e-9 of the
        // stock's volume, and it still removes material.
        let cube = 4000_f64.powi(3);
        assert!(!same_volume(cube, cube - 10., true));
    }
}
