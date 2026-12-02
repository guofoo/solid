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
            let mut first = None;
            let mut last = None;
            for u in eu::loopuse_edgeuses(b, lu)? {
                let e = eu::edge(b, u)?.ok_or_else(|| invalid("A STEP boundary lacks an edge"))?;
                let (a, z) = edge::start_end_vertices(b, e)?;
                let (a, z) = a
                    .zip(z)
                    .ok_or_else(|| invalid("A STEP edge lacks a vertex"))?;
                let Some(c) = edge::curve(b, e)? else {
                    // A singular parameter line on a sphere or cone maps to one vertex.
                    if a != z {
                        return Err(invalid(
                            "A STEP edge between distinct vertices has no curve",
                        ));
                    }
                    continue;
                };
                let forward = eu::orientation(b, u)? != OrientType::Opposite;
                let (start, end) = if forward { (a, z) } else { (z, a) };
                if last.is_some_and(|v| v != start) {
                    return Err(invalid("The exact face has a disconnected STEP boundary"));
                }
                first.get_or_insert(start);
                last = Some(end);
                let curve = if let Some(curve) = edges.get(&e) {
                    *curve
                } else {
                    let t = b.edge(e)?.interval;
                    for (id, parameter) in [(a, t.min()), (z, t.max())] {
                        if b.vertex(id)?
                            .point
                            .distance(c.evaluate_point(k, parameter)?)
                            > TOL
                        {
                            return Err(invalid("A boundary vertex is off its STEP curve"));
                        }
                    }
                    let mut vertex = |id: VertexId| -> Result<usize> {
                        if let Some(&v) = vertices.get(&id) {
                            return Ok(v);
                        }
                        let pt = r.xyz(p(b.vertex(id)?.point), true)?;
                        let v = r.entity(format!("VERTEX_POINT('',#{pt})"));
                        vertices.insert(id, v);
                        Ok(v)
                    };
                    let (v, w) = (vertex(a)?, vertex(z)?);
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
            if first != last {
                return Err(invalid("The exact face has an open STEP boundary"));
            }
            if !oriented.is_empty() {
                let l = r.entity(format!("EDGE_LOOP('',{})", refs(&oriented)));
                let bound = if b.loopuse(lu)?.orientation == OrientType::Same {
                    "FACE_OUTER_BOUND"
                } else {
                    "FACE_BOUND"
                };
                // The kernel walks the material side; STEP walks a face with material
                // on the left. An enclosed void is reversed once more by its shell.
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
