//! Sketch editor selections from the exact support. Only a person's command edits the document.
use super::*;
use dimensions::Pick;
use solid_engine::{Constraint, Curve, Profile, ProjectedCurve, ProjectedEdge, SketchGeometry, P2};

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
        self.names.as_ref() == names && self.authored.points == sketch.points &&
            self.authored.curves == sketch.curves && self.authored.constraints == sketch.constraints
    }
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
    pub fn remember(&mut self, sketch: &solid_model::Sketch, names: &[Option<solid_engine::PickName>],
        solved: Option<&Arc<SketchGeometry>>, failed: bool) -> bool {
        if let Some(solved) = solved {
            let changed = self.last.as_ref().is_none_or(|old| old.solved != *solved);
            self.last = Some(SketchPose { authored: Arc::new(SketchGeometry {
                points: sketch.points.clone(), curves: sketch.curves.clone(), constraints: sketch.constraints.clone(),
            }), names: names.into(), solved: solved.clone() });
            return changed;
        }
        if failed {
            if let Some(last) = self.last.as_ref().filter(|p| p.matches(sketch,names) && p.authored != p.solved) {
                self.failures.retain(|p| !p.matches(sketch,names));
                self.failures.push_front(last.clone());
                self.failures.truncate(solid_model::HISTORY);
            }
        } else {
            self.last = None;
        }
        false
    }

    fn at(&self, p: P2, reach: f64) -> Result<Vec<ProjectedEdge>, &'static str> {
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
            return Ok(vec![edge.clone()]);
        }
        let face = self.fill.iter().filter_map(|tri| Some((tri.depth_at(p)?,tri)))
            .max_by(|a,b| a.0.total_cmp(&b.0));
        match face {
            Some((_,triangle)) if !triangle.complete => Err("This face has an edge without a unique name. Pick individual edges."),
            Some((_,triangle)) => Ok(self.edges.iter().filter(|e| e.faces.contains(&triangle.face)).cloned().collect()),
            None => Ok(Vec::new()),
        }
    }
}
impl State {
    pub(super) fn display_pose(&self, id: ItemId) -> Option<Arc<SketchGeometry>> {
        let s = self.part_sketches.get(&id)?;
        let sketch = features::sketch(&self.doc,id)?;
        let names = &self.doc.item(id)?.pick_names;
        s.last.iter().chain(&s.failures).find(|p| p.matches(sketch,names)).map(|p| p.solved.clone())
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

    pub(super) fn choose_reference_at(&mut self, p: P2, reach: f64) -> Option<String> {
        let edit = self.editor.as_mut().filter(|e| e.choosing_reference)?;
        let Some(support) = self.part_sketches.get(&edit.id) else { return Some(EXACT.into()); };
        let edges = match support.at(p, reach) {
            Ok(edges) if edges.len() == 1 => edges,
            _ => return Some("Pick one replacement support edge.".into()),
        };
        edit.choosing_reference = false;
        edit.source_picks = edges;
        edit.source_point = Some((p,reach));
        Some(self.part_command(Action::Replace))
    }

    pub(super) fn pick_source_at(&mut self, p: P2, reach: f64, add: bool) -> Option<String> {
        let e = self.editor.as_mut()?;
        let hits = match self.part_sketches.get(&e.id)?.at(p, reach) {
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
        e.source_point = Some((p,reach));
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
        let source_point = e.source_point;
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
        if matches!(action,Action::Replace) && sources.is_empty() && !picked.is_empty() {
            self.editor.as_mut().unwrap().choosing_reference = true;
            return "Pick the replacement support edge.".into();
        }
        let catalogue = self.part_sketches.get(&id).map(|s| s.edges.clone()).unwrap_or_default();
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
                    let sk = features::sketch(doc, id).unwrap();
                    let links = match picked.as_slice() {
                        [Pick::Curve(c)] if sk.is_part_curve(*c) => vec![(*c,None)],
                        [Pick::Curve(c)] => sk.curves.iter().find(|r| r.0 == *c).and_then(|r| r.1.center())
                            .map(|p| sk.part_links(Some(p),None)).unwrap_or_default(),
                        [Pick::Point(p)] => sk.part_links(Some(*p),None),
                        [Pick::Label(k)] => sk.part_links(None,Some(*k)),
                        _ => vec![],
                    };
                    let [(curve, link)] = links[..] else {
                        return Err(if links.is_empty() { "Pick a referenced curve, point or dimension." }
                            else { "This point has several part references. Pick the curve or relation you want." }.into());
                    };
                    if matches!(action, Action::Replace) {
                        let [edge] = &sources[..] else {
                            return Err("Shift-click one replacement support edge.".into());
                        };
                        doc.replace_part_edge(id, curve, edge, source_point, &catalogue)?;
                        Ok((
                            format!("Reference updated to {}", edge.name.description),
                            vec![Pick::Curve(curve)],
                        ))
                    } else if let Some(k) = link {
                        doc.release_part_link(id, curve, k)?;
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
                if e.has_corner(true) { offer(a, Anchor::First, 0); }
                if e.has_corner(false) { offer(b, Anchor::Last, 0); }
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
    pub fn draw_relation(&self, doc: &mut Document, id: ItemId, corner: usize) -> Result<solid_model::DrawRelation, String> {
        let endpoint = match self.anchor {
            Anchor::First => self.edge.corner(true),
            Anchor::Last => self.edge.corner(false),
            _ => None,
        };
        let curve = doc.convert_edges(id, std::slice::from_ref(endpoint.as_ref().unwrap_or(&self.edge)), true)?[0];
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
        Ok(anchor.map_or(solid_model::DrawRelation::PointOn(corner, curve), |p| {
            solid_model::DrawRelation::Coincident(corner,p)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch_tools::{Drawing, Placement};
    use solid_engine::{Engine, MeshEngine};

    #[test]
    fn an_inferred_horizontal_line_keeps_both_part_snaps_and_alt_keeps_the_next_end_free() {
        let mut doc = Document::new();
        let stock = doc.add(solid_model::ShapeKind::Box);
        doc.set_shape(stock, solid_model::Shape::Box {width:80., height:10., depth:60.});
        let mut engine = MeshEngine::new();
        let input = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = input.face_at([0.,5.,0.], [0.,1.,0.]).unwrap() as usize;
        let (name,grid,plane) = input.sketch_support(face).unwrap();
        let frame = input.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let support=Support { edges:Arc::new(input.project_edges(&name,frame).unwrap()), ..Default::default() };
        let sk=doc.add_sketch(plane);
        doc.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
        let mut drawing=Drawing::default();
        drawing.choose(SketchTool::Centreline);
        for (i,p) in [[-40.,30.],[40.,27.5]].into_iter().enumerate(){
            let effect=drawing.place_on_part(support.snap(p,0.5).unwrap(),0.5,Placement::default());
            if i==1 { let msg=drawing.commit(&mut doc,sk,effect); assert!(msg.contains("Snapped"),"{msg}"); }
        }
        let g=doc.sketch_geometry(sk).unwrap();
        assert!(g.constraints.iter().any(|r|matches!(r.1,Constraint::PointOn(..))));
        assert!(g.constraints.iter().any(|r|matches!(r.1,Constraint::Coincident(..))));
        let names=doc.item(sk).unwrap().pick_names.clone();
        drawing.choose(SketchTool::Centreline);
        let free=Placement {free:true,point:None};
        drawing.place([0.,0.],0.5,free);
        let effect=drawing.place([40.,10.],0.5,free);
        drawing.commit(&mut doc,sk,effect);
        assert_eq!(doc.item(sk).unwrap().pick_names,names);
        assert_eq!(doc.sketch_geometry(sk).unwrap().constraints,g.constraints);
    }
    #[test]
    fn rounding_the_other_end_keeps_a_snapped_corner_and_rounding_its_own_end_reports_it_gone() {
        use solid_engine::{NodeTag, Solid};
        let mut doc = Document::new();
        let stock = doc.add(solid_model::ShapeKind::Box);
        doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60. });
        let mut engine = MeshEngine::new();
        let base = doc.tagged_solid_of(stock).unwrap();
        let mesh = engine.build(&base).unwrap();
        let face = mesh.face_at([0.,5.,0.],[0.,1.,0.]).unwrap() as usize;
        let (name,grid,plane) = mesh.sketch_support(face).unwrap();
        let frame = mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let support = Support { edges: Arc::new(mesh.project_edges(&name,frame).unwrap()), ..Default::default() };
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk,stock,name.clone(),grid,plane,(frame.position,frame.rotation)).unwrap();
        let mut draw=Drawing::default();
        draw.choose(SketchTool::Centreline);
        let corner=[40.,30.];
        let snap=support.snap(corner,0.5).unwrap();
        let ends=snap.edge.curve.unwrap().ends().unwrap();
        let opposite=*ends.iter().find(|p| **p!=corner).unwrap();
        draw.place_on_part(snap,0.5,Placement::default());
        let effect=draw.place([10.,12.],0.5,Placement {free:true,point:None});
        assert!(draw.commit(&mut doc,sk,effect).contains("Snapped"));
        for open in [&doc, &Document::from_json(&doc.to_json()).unwrap()] {
            let Solid::OnFace(query) = open.sketch_plane_query(sk).unwrap() else { panic!("face query") };
            let recipe=query.references.unwrap();
            for (at,removed) in [(opposite,false),(corner,true)] {
                let round = Solid::Fillet { solid:base.clone().into(), radius:3.,
                    edges:vec![[at[0],0.,-at[1]]] }.tagged(NodeTag::new(33,"Fillet 1"));
                let body=engine.build(&round).unwrap();
                assert!(body.exact);
                let eval=recipe.evaluate(&body.project_edges(&name,frame).unwrap());
                if removed {
                    let err=eval.expect_err("the consumed corner must not move to the tangent of the fillet");
                    assert!(err.message.contains("corner") && err.message.contains("Box 1") && err.message.contains("gone"),"{}",err.message);
                } else {
                    assert!(eval.unwrap().points.iter().any(|(_,p)|*p==corner));
                }
            }
        }
    }

}
