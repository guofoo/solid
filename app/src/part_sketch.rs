//! Sketch editor selections from the exact support. Only a person's command edits the document.
use super::*;
use dimensions::Pick;
use solid_engine::{Constraint, Curve, Profile, ProjectedCurve, ProjectedEdge, SketchGeometry, P2};

#[derive(Default)]
pub(super) struct Support {
    pub edges: Arc<Vec<ProjectedEdge>>,
    pub fill: Arc<Vec<[P2; 3]>>,
    pub authored: Option<SketchGeometry>,
    pub pose: Option<Arc<SketchGeometry>>,
}

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Convert,
    Replace,
    Release,
}

const EXACT: &str =
    "Part references need an exact support body. Wait for exact geometry or choose another body.";
fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn side(a: P2, b: P2, p: P2) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

impl Support {
    fn at(&self, p: P2, reach: f64) -> Vec<ProjectedEdge> {
        let edge = self
            .edges
            .iter()
            .filter_map(|e| {
                let d = e.curve.map(|c| distance(p, c.nearest(p))).or_else(|| {
                    e.trace
                        .windows(2)
                        .filter(|w| distance(w[0], w[1]) > 1e-8)
                        .map(|w| distance(p, ProjectedCurve::Line { a: w[0], b: w[1] }.nearest(p)))
                        .min_by(f64::total_cmp)
                })?;
                Some((e, d))
            })
            .filter(|(_, d)| *d <= reach)
            .min_by(|(a, x), (b, y)| x.total_cmp(y).then_with(|| b.boundary.cmp(&a.boundary)));
        if let Some((edge, _)) = edge {
            return vec![edge.clone()];
        }
        if self.fill.iter().any(|[a, b, c]| {
            let signs = [side(*a, *b, p), side(*b, *c, p), side(*c, *a, p)];
            signs.iter().all(|s| *s >= 0.) || signs.iter().all(|s| *s <= 0.)
        }) {
            self.edges.iter().filter(|e| e.boundary).cloned().collect()
        } else {
            vec![]
        }
    }
}
impl State {
    pub(super) fn display_pose(&self, id: ItemId) -> Option<Arc<SketchGeometry>> {
        let s = self.part_sketches.get(&id)?;
        if s.pose.is_some() && s.authored == self.doc.sketch_geometry(id) {
            s.pose.clone()
        } else {
            None
        }
    }
    pub(super) fn display_geometry(&self, id: ItemId) -> Option<SketchGeometry> {
        self.display_pose(id)
            .map(|g| (*g).clone())
            .or_else(|| self.doc.sketch_geometry(id))
    }
    pub(super) fn display_profile(&self, id: ItemId) -> Option<Profile> {
        if let Some(g) = self.display_pose(id) {
            Some(Profile {
                outlines: features::sketch(&self.doc, id)?
                    .outlines
                    .iter()
                    .map(|r| g.outline(&r.1).ok())
                    .collect::<Option<_>>()?,
            })
        } else {
            self.doc.profile_of(id)
        }
    }

    pub(super) fn pick_source_at(&mut self, p: P2, reach: f64, add: bool) -> Option<String> {
        let e = self.editor.as_mut()?;
        let hits = self.part_sketches.get(&e.id)?.at(p, reach);
        if hits.is_empty() {
            return None;
        }
        if !add {
            e.picked.clear();
            e.source_picks.clear();
        }
        for hit in hits {
            if let Some(i) = e.source_picks.iter().position(|other| *other == hit) {
                e.source_picks.remove(i);
            } else {
                e.source_picks.push(hit);
            }
        }
        Some(match e.source_picks.as_slice() {
            [] => "Support selection cleared".into(),
            [edge] => format!(
                "Picked {}. Convert it, or Shift-click a sketch item for Dimension",
                edge.name.description
            ),
            picks => format!("{} support edges selected", picks.len()),
        })
    }
    pub(super) fn part_command(&mut self, action: Action) -> String {
        let Some(e) = &self.editor else {
            return "Edit a sketch on a face first.".into();
        };
        let id = e.id;
        let pose = self.display_pose(id);
        let sources = e.source_picks.clone();
        let picked = e.picked.clone();
        if !matches!(action, Action::Release)
            && self
                .part_sketches
                .get(&id)
                .is_none_or(|s| s.edges.is_empty())
        {
            return EXACT.into();
        }
        if !matches!(action, Action::Release)
            && sources
                .iter()
                .any(|e| !self.part_sketches[&id].edges.contains(e))
        {
            return "The support changed. Pick its edges again.".into();
        }
        let result = self
            .doc
            .edit_on_part(id, pose.as_deref(), |doc| match action {
                Action::Convert => doc.convert_edges(id, &sources, false).map(|ids| {
                    let msg = format!(
                        "Converted {} support edge{}",
                        ids.len(),
                        if ids.len() == 1 { "" } else { "s" }
                    );
                    (msg, ids.into_iter().map(Pick::Curve).collect())
                }),
                Action::Release | Action::Replace => {
                    let [Pick::Curve(curve)] = picked[..] else {
                        return Err("Pick one referenced sketch curve.".into());
                    };
                    if matches!(action, Action::Replace) {
                        let [edge] = &sources[..] else {
                            return Err("Shift-click one replacement support edge.".into());
                        };
                        doc.replace_part_edge(id, curve, edge)?;
                        Ok((
                            format!("Reference updated to {}", edge.name.description),
                            vec![Pick::Curve(curve)],
                        ))
                    } else {
                        doc.release_part_edge(id, curve)?;
                        Ok((
                            "Released the curve. It can now be edited in the sketch.".into(),
                            vec![Pick::Curve(curve)],
                        ))
                    }
                }
            });
        match result {
            Ok((msg, picks)) => {
                let e = self.editor.as_mut().unwrap();
                e.source_picks.clear();
                e.picked = picks;
                msg
            }
            Err(msg) => msg,
        }
    }

    pub(super) fn dimension_to_source(&mut self) -> String {
        let e = self.editor.as_ref().unwrap();
        let id = e.id;
        let ([edge], [pick]) = (e.source_picks.as_slice(), e.picked.as_slice()) else {
            return "Pick one sketch point, circle or line and one straight support edge.".into();
        };
        if self
            .part_sketches
            .get(&id)
            .is_none_or(|s| !s.edges.contains(edge))
        {
            return EXACT.into();
        }
        let Some(ProjectedCurve::Line { a, b }) = edge.curve else {
            return "Pick a straight support edge for this distance.".into();
        };
        let g = self.display_geometry(id).unwrap();
        let (point, parallel) = match *pick {
            Pick::Point(p) => (p, None),
            Pick::Curve(c) => match g.curves.iter().find(|r| r.0 == c).map(|r| r.1) {
                Some(Curve::Line { a: p, b: q }) => {
                    let x = g.points.iter().find(|r| r.0 == p).unwrap().1;
                    let y = g.points.iter().find(|r| r.0 == q).unwrap().1;
                    if (side(a, b, x) - side(a, b, y)).abs()
                        > 1e-6 * distance(a, b) * distance(x, y)
                    {
                        return "Pick a parallel sketch line or one of its endpoints.".into();
                    }
                    (p, Some(c))
                }
                Some(c) => (c.center().unwrap(), None),
                None => return "Pick the sketch item again.".into(),
            },
            _ => return "Pick a sketch point, circle or straight line.".into(),
        };
        let p = g.points.iter().find(|r| r.0 == point).unwrap().1;
        let value = side(a, b, p).abs() / distance(a, b);
        let result = self.doc.edit_on_part(id, Some(&g), |doc| {
            let c = doc.convert_edges(id, std::slice::from_ref(edge), true)?[0];
            let mut relations = vec![Constraint::DistanceToLine(point, c, value)];
            if let Some(line) = parallel {
                relations.push(Constraint::Parallel(line, c));
            }
            doc.sketch_constrain_many(id, &relations)
        });
        match result {
            Ok(ids) => {
                let e = self.editor.as_mut().unwrap();
                e.picked = vec![Pick::Label(ids[0])];
                e.source_picks.clear();
                format!(
                    "Added {}",
                    self.doc.sketch_constraint_name(id, ids[0]).unwrap()
                )
            }
            Err(err) => err,
        }
    }
}

#[derive(Clone, Copy)]
enum Anchor {
    First,
    Last,
    Center,
    Curve,
}
#[derive(Clone)]
pub(crate) struct Snap {
    pub at: P2,
    edge: ProjectedEdge,
    anchor: Anchor,
}
impl Support {
    pub fn snap(&self, p: P2, reach: f64) -> Option<Snap> {
        let mut best: Option<(u8, f64, bool, Snap)> = None;
        for e in self.edges.iter() {
            let Some(c) = e.curve else { continue };
            let mut offer = |at, anchor, rank| {
                let d = distance(p, at);
                if d <= reach
                    && best
                        .as_ref()
                        .is_none_or(|(r, x, b, _)| (rank, d, !e.boundary) < (*r, *x, !*b))
                {
                    best = Some((
                        rank,
                        d,
                        e.boundary,
                        Snap {
                            at,
                            anchor,
                            edge: e.clone(),
                        },
                    ));
                }
            };
            if let Some([a, b]) = c.ends() {
                offer(a, Anchor::First, 0);
                offer(b, Anchor::Last, 0);
            }
            if let Some(center) = c.center() {
                offer(center, Anchor::Center, 0);
            }
            offer(c.nearest(p), Anchor::Curve, 1);
        }
        best.map(|(_, _, _, snap)| snap)
    }
}
impl Snap {
    pub fn attach(&self, doc: &mut Document, id: ItemId, point: u32) -> Result<(), String> {
        let curve = doc.convert_edges(id, std::slice::from_ref(&self.edge), true)?[0];
        let sk = features::sketch(doc, id).unwrap();
        let c = sk.curves.iter().find(|r| r.0 == curve).unwrap().1;
        let first = sk
            .part_curves
            .iter()
            .find(|r| r.0 == curve)
            .and_then(|r| r.1);
        let anchor = match self.anchor {
            Anchor::Center => c.center(),
            Anchor::First => first,
            Anchor::Last => c.ends().map(|(a, b)| if Some(a) == first { b } else { a }),
            Anchor::Curve => None,
        };
        if anchor == Some(point) {
            return Ok(());
        }
        let relation = anchor.map_or(Constraint::PointOn(point, curve), |q| {
            Constraint::Coincident(point, q)
        });
        doc.sketch_constrain(id, relation)?;
        Ok(())
    }
}
