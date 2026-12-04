//! Sketch editor selections from the exact support. Only a person's command edits the document.
use super::*;
use dimensions::Pick;
use solid_engine::{Constraint, Curve, Profile, ProjectedCurve, ProjectedEdge, RoundDistanceFrom, RoundMeasure, SketchGeometry, P2};

#[derive(Default)]
pub(super) struct Support {
    pub edges: Arc<Vec<ProjectedEdge>>,
    pub fill: Arc<Vec<solid_engine::ProjectedFaceTriangle>>,
    last: Option<SketchPose>,
    // A repaired sketch and the same sketch after Undo can have different last good poses.
    // Keep only failures whose evaluated geometry differs from the coordinates in the file.
    failures: std::collections::VecDeque<SketchPose>,
}

#[derive(Clone)]
struct SketchPose {
    authored: Arc<SketchGeometry>,
    names: Arc<[Option<solid_engine::PickName>]>,
    solved: Arc<SketchGeometry>,
}

impl SketchPose {
    fn matches(&self, sketch: &solid_model::Sketch, names: &[Option<solid_engine::PickName>]) -> bool {
        self.names.as_ref() == names
            && self.authored.points == sketch.points
            && self.authored.curves == sketch.curves
            && self.authored.constraints == sketch.constraints
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Convert,
    Replace,
    Release,
}

pub(super) const FIXED: &str = "Part references need an exact support body. This sketch is fixed. Convert, dimensions and snaps to the part need a named face.";
pub(super) const REPLACE_FIXED: &str = "Finish the sketch, then press Replace Reference and pick a named flat face.";
const EXACT: &str =
    "Part references need an exact support body. Wait for exact geometry or choose another body.";
fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn side(a: P2, b: P2, p: P2) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

// When two projections coincide, the sketch's own boundary wins. Between
// other coincident edges the visible one wins, including when snapping to a rim centre.
fn compare_hits(p: P2, a: (&ProjectedEdge, f64), b: (&ProjectedEdge, f64)) -> std::cmp::Ordering {
    if (a.1 - b.1).abs() > 1e-8 {
        return a.1.total_cmp(&b.1);
    }
    b.0.boundary
        .cmp(&a.0.boundary)
        .then_with(|| a.0.seen_edge_on.cmp(&b.0.seen_edge_on))
        .then_with(|| b.0.depth_at(p).total_cmp(&a.0.depth_at(p)))
}

impl Support {
    pub(super) fn on_face(
        mesh: &Mesh,
        name: &solid_engine::PickName,
        frame: solid_engine::SketchFrame,
    ) -> Option<Self> {
        Some(Self {
            edges: Arc::new(mesh.project_edges(name, frame).ok()?),
            fill: Arc::new(mesh.project_face_fill(frame)),
            ..Self::default()
        })
    }
    pub fn remember(
        &mut self,
        sketch: &solid_model::Sketch,
        names: &[Option<solid_engine::PickName>],
        solved: Option<&Arc<SketchGeometry>>,
        failed: bool,
    ) -> bool {
        if let Some(solved) = solved {
            let changed = self.last.as_ref().is_none_or(|old| old.solved != *solved);
            self.last = Some(SketchPose {
                authored: Arc::new(SketchGeometry {
                    points: sketch.points.clone(),
                    curves: sketch.curves.clone(),
                    constraints: sketch.constraints.clone(),
                }),
                names: names.into(),
                solved: solved.clone(),
            });
            return changed;
        }
        if failed {
            if let Some(last) = self
                .last
                .as_ref()
                .filter(|p| p.matches(sketch, names) && p.authored != p.solved)
            {
                self.failures.retain(|p| !p.matches(sketch, names));
                self.failures.push_front(last.clone());
                self.failures.truncate(solid_model::HISTORY);
            }
        } else {
            self.last = None;
        }
        false
    }

    fn at(&self, p: P2, reach: f64, allow_face: bool) -> Result<Vec<ProjectedEdge>, &'static str> {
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
            .min_by(|&a, &b| compare_hits(p, a, b));
        if let Some((edge, _)) = edge {
            return Ok(vec![edge.clone()]);
        }
        if !allow_face { return Ok(Vec::new()); }
        let face = self
            .fill
            .iter()
            .filter_map(|tri| Some((tri.depth_at(p)?, tri)))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        match face {
            Some((_, triangle)) if !triangle.complete => {
                Err("This face has an edge without a unique name. Pick individual edges.")
            }
            Some((_, triangle)) => Ok(self
                .edges
                .iter()
                .filter(|e| e.faces.contains(&triangle.face))
                .cloned()
                .collect()),
            None => Ok(Vec::new()),
        }
    }
}
impl State {
    pub(super) fn display_pose(&self, id: ItemId) -> Option<Arc<SketchGeometry>> {
        let s = self.part_sketches.get(&id)?;
        let sketch = features::sketch(&self.doc, id)?;
        let names = &self.doc.item(id)?.pick_names;
        s.last
            .iter()
            .chain(&s.failures)
            .find(|p| p.matches(sketch, names))
            .map(|p| p.solved.clone())
    }
    pub(super) fn display_geometry(&self, id: ItemId) -> Option<SketchGeometry> {
        self.display_pose(id)
            .map(|g| (*g).clone())
            .or_else(|| self.doc.sketch_geometry(id))
    }
    /// At a coincident rim the editable sketch curve gets the pick before the
    /// construction curve used to hold its snap. Keep all other ties in sketch order.
    pub(super) fn pick_geometry(&self, id: ItemId) -> Option<SketchGeometry> {
        let mut geometry = self.display_geometry(id)?;
        let sketch = features::sketch(&self.doc, id)?;
        geometry.points.retain(|(id, _)| !sketch.is_datum_point(*id));
        geometry.curves.retain(|(id, _)| sketch.datum_axis(*id).is_none());
        if !sketch.part_curves.is_empty() {
            geometry.curves.sort_by_key(|(curve, _)| {
                sketch.is_part_curve(*curve) && sketch.is_construction(*curve)
            });
        }
        Some(geometry)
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

    pub(super) fn choose_reference_at(&mut self, p: P2, reach: f64) -> Option<String> {
        let edit = self.editor.as_mut().filter(|e| e.choosing_reference)?;
        let Some(support) = self.part_sketches.get(&edit.id) else {
            return Some(EXACT.into());
        };
        let edges = match support.at(p, reach, true) {
            Ok(edges) if edges.len() == 1 => edges,
            _ => return Some("Pick one replacement support edge.".into()),
        };
        edit.choosing_reference = false;
        edit.source_picks = edges;
        edit.source_point = Some((p, reach));
        Some(self.part_command(Action::Replace))
    }

    pub(super) fn pick_source_at(&mut self, p: P2, reach: f64, add: bool, allow_face: bool) -> Option<String> {
        let e = self.editor.as_mut()?;
        let hits = match self.part_sketches.get(&e.id)?.at(p, reach, allow_face) {
            Ok(hits) => hits,
            Err(reason) => return Some(reason.into()),
        };
        if hits.is_empty() {
            return None;
        }
        if !add {
            e.picked.clear();
            e.source_picks.clear();
        }
        e.source_point = Some((p, reach));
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
            return "Edit a sketch first.".into();
        };
        let id = e.id;
        if self.doc.item(id).is_some_and(|item| item.is_fixed_face_sketch()) {
            return if matches!(action, Action::Replace) { REPLACE_FIXED } else { FIXED }.into();
        }
        let pose = self.display_pose(id);
        let sources = e.source_picks.clone();
        let source_point = e.source_point;
        let picked = e.picked.clone();
        if !matches!(action, Action::Release)
            && self.part_sketches.get(&id).is_none_or(|s| s.edges.is_empty())
        {
            return EXACT.into();
        }
        if !matches!(action, Action::Release)
            && sources.iter().any(|e| !self.part_sketches[&id].edges.contains(e))
        {
            return "The support changed. Pick its edges again.".into();
        }
        if matches!(action, Action::Replace) && sources.is_empty() && !picked.is_empty() {
            self.editor.as_mut().unwrap().choosing_reference = true;
            return "Pick the replacement support edge.".into();
        }
        let catalogue = self
            .part_sketches
            .get(&id)
            .map(|s| s.edges.clone())
            .unwrap_or_default();
        let result = self.doc.edit_on_part(id, pose.as_deref(), |doc| match action {
            Action::Convert => doc.convert_edges(id, &sources, false).map(|ids| {
                let msg = format!(
                    "Converted {} support edge{}",
                    ids.len(),
                    if ids.len() == 1 { "" } else { "s" }
                );
                (msg, ids.into_iter().map(Pick::Curve).collect())
            }),
            Action::Release | Action::Replace => {
                let sk = features::sketch(doc, id).unwrap();
                let links = match picked.as_slice() {
                    [Pick::Curve(c)] if sk.is_part_curve(*c) => vec![(*c, None)],
                    [Pick::Curve(c)] => sk.curve_part_links(*c),
                    [Pick::Point(p)] => sk.part_links(Some(*p), None),
                    [Pick::Label(k)] => sk.part_links(None, Some(*k)),
                    _ => vec![],
                };
                let curve = links
                    .first()
                    .ok_or("Pick a referenced curve, point or dimension.")?
                    .0;
                if links.iter().any(|r| r.0 != curve) {
                    return Err(
                        "This geometry has several part references. Pick the curve or relation you want."
                            .into(),
                    );
                }
                let labels: Vec<_> = links.into_iter().filter_map(|r| r.1).collect();
                if matches!(action, Action::Replace) {
                    let [edge] = &sources[..] else {
                        return Err("Shift-click one replacement support edge.".into());
                    };
                    let name = doc.replace_part_edge(id, curve, &labels, edge, source_point, &catalogue)?;
                    Ok((format!("Reference updated to {name}"), picked.clone()))
                } else if !labels.is_empty() {
                    doc.release_part_links(id, curve, &labels)?;
                    Ok(("Released the relation to the part.".into(), vec![]))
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
        let edges = e.source_picks.as_slice();
        if self.part_sketches.get(&id).is_none_or(|s| !edges.iter().all(|edge| s.edges.contains(edge))) {
            return EXACT.into();
        }
        let g = self.display_geometry(id).unwrap();
        let result = self.doc.edit_on_part(id, Some(&g), |doc| {
            if let [first, second] = edges {
                if e.picked.is_empty() {
                    let gap = first.dimension_gap(second)?;
                    let ids = doc.convert_edges(id, edges, true)?;
                    let g = doc.sketch_geometry(id).unwrap();
                    let measure = if let Some([point, _]) = g.dimension_ends(ids[0]) {
                        Constraint::DistanceToLine(point, ids[1], gap)
                    } else {
                        let centre = |k| g.curves.iter().find(|r| r.0 == k).and_then(|r| r.1.center());
                        Constraint::Distance(centre(ids[0]).unwrap(), centre(ids[1]).unwrap(), gap)
                    };
                    return doc.sketch_constrain_many(id, &[measure]);
                }
            }
            let [edge] = edges else {
                return Err("Pick two parallel edges, two round edges, or a sketch item and one support edge.".into());
            };
            if e.picked.is_empty() {
                let size = match edge.curve {
                    Some(ProjectedCurve::Line {a,b}) => distance(a,b),
                    Some(ProjectedCurve::Arc {center,start,..}) => distance(center,start),
                    Some(ProjectedCurve::Circle {radius,..}) => 2.*radius,
                    None => return Err(ProjectedEdge::round_dimension_refusal().into()),
                };
                let c = doc.convert_edges(id, std::slice::from_ref(edge), true)?[0];
                let measure = match edge.curve {
                    Some(ProjectedCurve::Line {..}) => Constraint::Length(c,size),
                    Some(ProjectedCurve::Circle {..}) => Constraint::Diameter(c,size),
                    _ => Constraint::Radius(c,size),
                };
                return doc.sketch_constrain_many(id,&[measure]);
            }
            let [pick] = e.picked.as_slice() else {
                return Err("Pick one sketch point or line and one support edge.".into());
            };
            let shape = edge.curve.ok_or_else(ProjectedEdge::round_dimension_refusal)?;
            let allocated;
            let (pick, geometry) = if matches!(pick, Pick::Datum(_)) {
                let pick = pick.materialize(doc, id)?;
                allocated = doc.sketch_geometry(id).unwrap();
                (pick, &allocated)
            } else {
                (*pick, &g)
            };
            let ProjectedCurve::Line { a, b } = shape else {
                let from = match pick {
                    Pick::Point(p) => RoundDistanceFrom::Point(p),
                    Pick::Curve(c) if matches!(geometry.curves.iter().find(|r| r.0 == c).map(|r| r.1), Some(Curve::Line { .. })) => RoundDistanceFrom::Line(c),
                    _ => return Err("Pick a sketch point or line to dimension to the rim.".into()),
                };
                let rim = doc.convert_edges(id, std::slice::from_ref(edge), true)?[0];
                let g = doc.sketch_geometry(id).unwrap();
                let c = g.dimension_to_round(from, rim, RoundMeasure::Centre)
                    .ok_or("Pick a point or line and a round edge parallel to the sketch plane.")?;
                let c = fields::dimension_from_geometry(c);
                return doc.sketch_constrain_dimension(id, c, None).map(|key| vec![key]);
            };
            let point_at = |id| geometry.points.iter().find(|r| r.0 == id).unwrap().1;
            let (point, parallel) = match pick {
                Pick::Point(p) => (p, None),
                Pick::Curve(c) => match geometry.curves.iter().find(|r| r.0 == c).map(|r| r.1) {
                    Some(Curve::Line { a: p, b: q }) => {
                        let x = point_at(p);
                        let y = point_at(q);
                        if (side(a, b, x) - side(a, b, y)).abs() > 1e-6 * distance(a, b) * distance(x, y) {
                            return Err("Pick a parallel sketch line or one of its endpoints.".into());
                        }
                        (p, Some(c))
                    }
                    Some(c) => (c.center().unwrap(), None),
                    None => return Err("Pick the sketch item again.".into()),
                },
                _ => return Err("Pick a sketch point, circle or straight line.".into()),
            };
            let value = side(a, b, point_at(point)).abs() / distance(a, b);
            let c = doc.convert_edges(id, std::slice::from_ref(edge), true)?[0];
            // truth2: the measure without the solver's noise; the exact measure only where the
            // sketch already fixes it a hair away.
            let shown = crate::fields::without_noise(value);
            let parallel = parallel.map(|line| (line, c));
            doc.sketch_constrain_dimension(id, Constraint::DistanceToLine(point, c, shown), parallel).or_else(|why| {
                if shown == value { return Err(why); }
                doc.sketch_constrain_dimension(id, Constraint::DistanceToLine(point, c, value), parallel)
            }).map(|key| vec![key])
        });
        match result {
            Ok(ids) => {
                let e = self.editor.as_mut().unwrap();
                e.picked = vec![Pick::Label(ids[0])];
                e.source_picks.clear();
                format!("Added {}", self.doc.sketch_constraint_name(id, ids[0]).unwrap())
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
    /// The part's edges as the document ranks them with the sketch's own curves (N-101), and
    /// the index in `edges` of each.
    /// Where two projections coincide, the one first in this order is the one a point is tied to:
    /// the sketch's own boundary, then the edge not seen edge on, then the visible one.
    pub fn part_edges(&self) -> (Vec<usize>, Vec<solid_model::PartEdge>) {
        let mut order: Vec<usize> = (0..self.edges.len()).filter(|&i| self.edges[i].unique && self.edges[i].curve.is_some()).collect();
        let middle = |e: &ProjectedEdge| e.curve.map_or([0.; 2], |c| c.nearest(c.ends().map_or_else(|| c.center().unwrap_or([0.; 2]), |[a, b]| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.])));
        order.sort_by(|&i, &j| {
            let (a, b) = (&self.edges[i], &self.edges[j]);
            b.boundary.cmp(&a.boundary).then_with(|| a.seen_edge_on.cmp(&b.seen_edge_on))
                .then_with(|| b.depth_at(middle(b)).total_cmp(&a.depth_at(middle(a)))).then(i.cmp(&j))
        });
        order.into_iter().filter_map(|i| {
            let e = &self.edges[i];
            Some((i, solid_model::PartEdge { curve: e.curve?, ends: [e.has_corner(true), e.has_corner(false)], name: Some(e.name.clone()) }))
        }).unzip()
    }

    /// The part's snap at `p`, as the document ranks the part's edges alone (tests of the
    /// part's snaps; the window asks `State::on_curve_at`, with the sketch's curves too).
    #[cfg(test)]
    pub fn snap(&self, p: P2, reach: f64) -> Option<Snap> {
        let (index, edges) = self.part_edges();
        let on = Document::place_on_edges(&edges, p, p, reach)?;
        on.ties.iter().find_map(|t| match *t {
            solid_model::SketchTie::Edge(i, anchor) => self.snap_at(*index.get(i)?, anchor, on.at),
            _ => None,
        })
    }

    /// The snap the document chose on edge `index` (of `edges`), at `at`.
    pub fn snap_at(&self, index: usize, anchor: solid_model::EdgeAnchor, at: P2) -> Option<Snap> {
        let anchor = match anchor {
            solid_model::EdgeAnchor::First => Anchor::First,
            solid_model::EdgeAnchor::Last => Anchor::Last,
            solid_model::EdgeAnchor::Center => Anchor::Center,
            solid_model::EdgeAnchor::Curve => Anchor::Curve,
        };
        Some(Snap { at, edge: self.edges.get(index)?.clone(), anchor })
    }
}
impl Snap {
    pub fn draw_relation(
        &self,
        doc: &mut Document,
        id: ItemId,
        corner: usize,
    ) -> Result<solid_model::DrawRelation, String> {
        let endpoint = match self.anchor {
            Anchor::First => self.edge.corner(true),
            Anchor::Last => self.edge.corner(false),
            _ => None,
        };
        let curve = doc.convert_edges(
            id,
            std::slice::from_ref(endpoint.as_ref().unwrap_or(&self.edge)),
            true,
        )?[0];
        let sk = features::sketch(doc, id).unwrap();
        let c = sk.curves.iter().find(|r| r.0 == curve).unwrap().1;
        let first = sk.part_curves.iter().find(|r| r.0 == curve).and_then(|r| r.1);
        let anchor = match self.anchor {
            Anchor::Center => c.center(),
            Anchor::First => first,
            Anchor::Last => c.ends().map(|(a, b)| if Some(a) == first { b } else { a }),
            Anchor::Curve => None,
        };
        Ok(
            anchor.map_or(solid_model::DrawRelation::PointOn(corner, curve), |p| {
                solid_model::DrawRelation::Coincident(corner, p)
            }),
        )
    }
}

#[cfg(test)]
mod tests;
