use crate::display::{cross, dot, sub};
use crate::{BoolMode, Mesh, Solid};
use std::collections::HashMap;

/// Measurements of the result of a Boolean operation, in tool order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombinationReport {
    pub unchanged_tool: Option<usize>,
    pub separate_pieces: bool,
    /// At least one individually checked feature copy changes no material.
    pub ineffective_copy: bool,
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
    pub(crate) fn measured(mode: BoolMode, volumes: &[f64], mesh: &Mesh, exact: bool) -> Self {
        let same = |a, b| same_volume(a, b, exact);
        let unchanged_tool = if mode == BoolMode::Union {
            volumes.windows(2).position(|v| same(v[0], v[1]))
        } else {
            same(volumes[0], *volumes.last().unwrap()).then_some(0)
        };
        Self {
            unchanged_tool,
            separate_pieces: mode == BoolMode::Union && pieces(mesh) > 1,
            ineffective_copy: false,
        }
    }
}

impl CombinationReport {
    /// Pieces that do not touch are reported only when the tools made one: a part that was
    /// already in pieces says nothing new. `stock` is read only when the result is apart.
    pub(crate) fn compare_pieces<E>(&mut self, result: &Mesh, stock: impl FnOnce() -> Result<Mesh, E>) -> Result<(), E> {
        if self.separate_pieces {
            self.separate_pieces = pieces(result) > pieces(&stock()?);
        }
        Ok(())
    }
}

fn same_volume(a: f64, b: f64, exact: bool) -> bool {
    let scale = a.abs().max(b.abs());
    let rounding = 128. * f64::EPSILON * scale;
    // The B-rep volume integral may be asked for a relative accuracy of 1e-9, so
    // splitting the same surfaces can move it by that much. Accept that noise only
    // below half the 0.001 mm3 the window shows: a real 10 mm3 pocket in a large
    // block is still a change, while a cut in air beside a rounded shell is not.
    let integral = if exact { (1e-9 * scale).min(5e-4) } else { 0. };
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

/// Two boxes that may share a point, with `margin` to spare (mm).
pub(crate) fn boxes_meet(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3]), margin: f64) -> bool {
    (0..3).all(|i| a.0[i] - margin <= b.1[i] && b.0[i] - margin <= a.1[i])
}

// Count outward shells only. Inner cavity shells have negative oriented volume.
// Work in feature coordinates and weld tessellation seams below modelling precision.
pub(crate) fn pieces(mesh: &Mesh) -> usize {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let span = (0..3)
        .map(|i| f64::from(mesh.max[i]) - f64::from(mesh.min[i]))
        .fold(0., f64::max);
    if span == 0. {
        return 0;
    }
    let origin = mesh.source_positions[0];
    let mut points = HashMap::new();
    let mut parent = Vec::new();
    let ids: Vec<_> = mesh
        .source_positions
        .iter()
        .map(|&p| {
            let key = sub(p, origin).map(|v| (v / (span * 1e-12)).round() as i64);
            *points.entry(key).or_insert_with(|| {
                let i = parent.len();
                parent.push(i);
                i
            })
        })
        .collect();
    for t in mesh.indices.chunks_exact(3) {
        let a = root(&mut parent, ids[t[0] as usize]);
        for &i in &t[1..] {
            let b = root(&mut parent, ids[i as usize]);
            parent[b] = a;
        }
    }
    let mut volumes = HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        let r = root(&mut parent, ids[t[0] as usize]);
        let a = mesh.source_positions[t[0] as usize];
        let (o, v) = volumes.entry(r).or_insert((a, 0.));
        *v += dot(
            sub(a, *o),
            cross(
                sub(mesh.source_positions[t[1] as usize], *o),
                sub(mesh.source_positions[t[2] as usize], *o),
            ),
        );
    }
    volumes.values().filter(|(_, v)| *v > 0.).count()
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
