use crate::display::{cross, dot, sub};
use crate::{BoolMode, Mesh, Solid};
use std::collections::HashMap;

/// Measurements of the result of a Boolean operation, in tool order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombinationReport {
    pub unchanged_tool: Option<usize>,
    pub separate_pieces: bool,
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
    pub(crate) fn measured(mode: BoolMode, volumes: &[f64], mesh: &Mesh) -> Self {
        let same = |a: f64, b: f64| (a - b).abs() <= 128. * f64::EPSILON * a.abs().max(b.abs());
        let unchanged_tool = if mode == BoolMode::Union {
            volumes.windows(2).position(|v| same(v[0], v[1]))
        } else {
            same(volumes[0], *volumes.last().unwrap()).then_some(0)
        };
        Self {
            unchanged_tool,
            separate_pieces: mode == BoolMode::Union && separate(mesh),
        }
    }
}

// Count outward shells only. Inner cavity shells have negative oriented volume.
// Work in feature coordinates and weld tessellation seams below modelling precision.
fn separate(mesh: &Mesh) -> bool {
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
        return false;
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
    volumes.values().filter(|(_, v)| *v > 0.).take(2).count() == 2
}
