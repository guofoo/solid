//! The tool selects a tangent chain. Use only sharp, incident B-rep edges to
//! form it, and keep their individual representatives for the kernel selector.
use crate::display::{dot, sub};
use crate::{BuildError, EdgeInfo, P3};
use makepad_csg_graph::BrepEntity;
use std::collections::{HashSet, VecDeque};

pub(super) struct Chain {
    pub info: EdgeInfo,
    pub points: Vec<P3>,
    pub members: Vec<P3>,
    pub ids: Vec<u32>,
}

fn together(a: P3, b: P3) -> bool {
    let d = sub(a, b);
    dot(d, d) < 1e-12
}

impl Chain {
    pub fn distance_squared(&self, p: P3) -> f64 {
        self.points
            .windows(2)
            .map(|w| {
                let closest = makepad_csg_brep_model::query::on_segment(p, w[0], w[1]);
                let d = sub(closest, p);
                dot(d, d)
            })
            .fold(f64::INFINITY, f64::min)
    }
}

/// Of a chain's members, the one whose own line passes nearest the point: the edge picked there.
pub(super) fn nearest_member(edges: &[BrepEntity], ids: &[u32], point: P3) -> Option<u32> {
    edges.iter().filter(|e| ids.contains(&e.id) && e.points.len() >= 2).map(|e| {
        let d = e.points.windows(2).map(|w| {
            let closest = makepad_csg_brep_model::query::on_segment(point, w[0], w[1]);
            let d = sub(closest, point);
            dot(d, d)
        }).fold(f64::INFINITY, f64::min);
        (e.id, d)
    }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
}

pub(super) fn chains(
    edges: &[BrepEntity],
    stop: &dyn Fn() -> bool,
) -> Result<Vec<Chain>, BuildError> {
    let samples: Vec<_> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            !e.smooth && e.points.len() >= 2 && e.faces.len() == 2 && e.faces[0] != e.faces[1]
        })
        .map(|(i, e)| (i, e.points.as_slice()))
        .collect();
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    for &(i, _) in &samples {
        crate::mesh_engine::check_cancelled(stop)?;
        if visited.contains(&i) {
            continue;
        }
        let ids = makepad_csg_brep_model::names::chain(&samples, &[i]);
        let mut points: VecDeque<P3> = edges[i].points.iter().copied().collect();
        let mut members = vec![edges[i].at];
        let mut member_ids = vec![edges[i].id];
        let mut length = edges[i].size;
        visited.insert(i);
        for j in ids.into_iter().skip(1) {
            if visited.contains(&j) {
                continue;
            }
            let p = &edges[j].points;
            let (a, b) = (p[0], p[p.len() - 1]);
            let (first, last) = (points[0], points[points.len() - 1]);
            if together(last, a) {
                points.extend(p.iter().skip(1));
            } else if together(last, b) {
                points.extend(p.iter().rev().skip(1));
            } else if together(first, a) {
                for &q in p.iter().skip(1) {
                    points.push_front(q);
                }
            } else if together(first, b) {
                for &q in p.iter().rev().skip(1) {
                    points.push_front(q);
                }
            } else {
                continue;
            }
            visited.insert(j);
            member_ids.push(edges[j].id);
            members.push(edges[j].at);
            length += edges[j].size;
        }
        let points: Vec<_> = points.into();
        let closed = together(points[0], points[points.len() - 1]);
        let mut middle = members[0];
        if members.len() > 1 {
            let lengths = points.windows(2).map(|p| {
                let v = sub(p[1], p[0]);
                dot(v, v).sqrt()
            });
            let mut left = 0.5 * lengths.clone().sum::<f64>();
            for (p, len) in points.windows(2).zip(lengths) {
                if len > 0. && left <= len {
                    middle = std::array::from_fn(|axis| {
                        p[0][axis] + (p[1][axis] - p[0][axis]) * left / len
                    });
                    break;
                }
                left -= len;
            }
        }
        result.push(Chain {
            points,
            members,
            ids: member_ids,
            info: EdgeInfo {
                length,
                middle,
                closed,
            },
        });
    }
    Ok(result)
}

/// Of each shown edge (by its index among the body's edges), the tangent run a finish picked
/// on it covers, named by the first shown edge of the run: the chain [`chains`] gives the
/// finish selector, said by the panel ("runs on over 6 edges", smalls2 B).
pub(crate) fn runs(edges: &[BrepEntity], shown: &[usize]) -> Vec<u32> {
    let samples: Vec<_> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            !e.smooth && e.points.len() >= 2 && e.faces.len() == 2 && e.faces[0] != e.faces[1]
        })
        .map(|(i, e)| (i, e.points.as_slice()))
        .collect();
    let index: std::collections::HashMap<usize, u32> = shown.iter().enumerate().map(|(d, &m)| (m, d as u32)).collect();
    let mut run = vec![u32::MAX; shown.len()];
    for (d, &member) in shown.iter().enumerate() {
        if run[d] != u32::MAX { continue; }
        run[d] = d as u32;
        for j in makepad_csg_brep_model::names::chain(&samples, &[member]) {
            if let Some(&other) = index.get(&j) {
                if run[other as usize] == u32::MAX { run[other as usize] = d as u32; }
            }
        }
    }
    run
}
