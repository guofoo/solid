use super::geometry::p;
use super::*;
use makepad_csg_brep::nurbs::b_spline_surface_n_lib::p2::OrientType;
use makepad_csg_brep::{
    kernel::Kernel,
    topology::{brep, edge, edgeuse::p1 as eu, Brep, EdgeId, ShellId, VertexId},
};
use std::collections::{BTreeMap, HashMap};

pub(super) fn body(r: &mut Records, k: &Kernel, b: &mut Brep, name: &str) -> Result<Vec<usize>> {
    let mut vertices = HashMap::<VertexId, usize>::new();
    let mut edges = HashMap::<EdgeId, usize>::new();
    let mut shells = BTreeMap::<u32, (ShellId, Vec<usize>, HashMap<EdgeId, [usize; 2]>)>::new();
    for id in brep::p1::faces(b, None)? {
        let (fu, _) = makepad_csg_brep_model::tess::material_use(b, id)?;
        let shell = b
            .faceuse(fu)?
            .shell
            .ok_or_else(|| invalid("A STEP face lacks a shell"))?;
        let region = b
            .shell(shell)?
            .region
            .ok_or_else(|| invalid("A STEP shell has no material region"))?;
        let inner = b.region(region)?.shells.first() != Some(&shell);
        let (_, faces, uses) = shells
            .entry(shell.index())
            .or_insert_with(|| (shell, Vec::new(), HashMap::new()));
        let (s, sense) = r.surface(k, b, id)?;
        let mut bounds = Vec::new();
        for lu in eu::faceuse_loopuses(b, fu, false, None)? {
            let mut oriented = Vec::new();
            for u in eu::loopuse_edgeuses(b, lu)? {
                let e = eu::edge(b, u)?.ok_or_else(|| invalid("A STEP boundary lacks an edge"))?;
                let Some(c) = edge::curve(b, e)? else {
                    continue;
                }; // zero-length edge at a pole
                let forward = eu::orientation(b, u)? != OrientType::Opposite;
                let curve = if let Some(curve) = edges.get(&e) {
                    *curve
                } else {
                    let (a, z) = edge::start_end_vertices(b, e)?;
                    let mut vertex = |id: Option<VertexId>| -> Result<usize> {
                        let id = id.ok_or_else(|| invalid("A STEP edge lacks a vertex"))?;
                        if let Some(&v) = vertices.get(&id) {
                            return Ok(v);
                        }
                        let pt = r.xyz(p(b.vertex(id)?.point), true)?;
                        let v = r.entity(format!("VERTEX_POINT('',#{pt})"));
                        vertices.insert(id, v);
                        Ok(v)
                    };
                    let (v, w) = (vertex(a)?, vertex(z)?);
                    let t = b.edge(e)?.interval;
                    let (g, same) = r.curve(k, c, t.min(), t.max())?;
                    let edge = r.entity(format!("EDGE_CURVE('',#{v},#{w},#{g},{})", logical(same)));
                    edges.insert(e, edge);
                    edge
                };
                uses.entry(e).or_default()[usize::from(forward)] += 1;
                oriented.push(r.entity(format!(
                    "ORIENTED_EDGE('',*,*,#{curve},{})",
                    logical(forward)
                )));
            }
            if !oriented.is_empty() {
                let l = r.entity(format!("EDGE_LOOP('',{})", refs(&oriented)));
                let bound = if b.loopuse(lu)?.orientation == OrientType::Same {
                    "FACE_OUTER_BOUND"
                } else {
                    "FACE_BOUND"
                };
                bounds.push(r.entity(format!("{bound}('',#{l},{})", logical(inner))));
            }
        }
        if bounds.is_empty() {
            return Err(invalid("An exact face has no STEP boundary"));
        }
        faces.push(r.entity(format!(
            "ADVANCED_FACE('',{},#{s},{})",
            refs(&bounds),
            logical(sense != inner)
        )));
    }
    let mut solids = Vec::new();
    let mut regions = BTreeMap::new();
    for (_, (sid, faces, uses)) in shells {
        if uses.values().any(|pair| *pair != [1, 1]) {
            return Err(invalid(
                "The exact shell has an open or non-manifold STEP boundary",
            ));
        }
        let region = b
            .shell(sid)?
            .region
            .ok_or_else(|| invalid("A STEP shell has no material region"))?;
        let shell = r.entity(format!("CLOSED_SHELL('',{})", refs(&faces)));
        let (outer, voids) = regions
            .entry(region.index())
            .or_insert_with(|| (None, Vec::new()));
        if b.region(region)?.shells.first() == Some(&sid) {
            *outer = Some(shell);
        } else {
            voids.push(r.entity(format!("ORIENTED_CLOSED_SHELL('',*,#{shell},.F.)")));
        }
    }
    for (_, (outer, voids)) in regions {
        let outer = outer.ok_or_else(|| invalid("An exact material region has no outer shell"))?;
        solids.push(if voids.is_empty() {
            r.entity(format!("MANIFOLD_SOLID_BREP({name},#{outer})"))
        } else {
            r.entity(format!("BREP_WITH_VOIDS({name},#{outer},{})", refs(&voids)))
        });
    }
    if solids.is_empty() {
        return Err(invalid("There are no closed exact shells"));
    }
    Ok(solids)
}
