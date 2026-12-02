use super::{
    geometry::{Explain, Geometry},
    part21::*,
};
use makepad_csg_brep::{
    geom::attribute::{AttributeStore, ObjectKey},
    kernel::Kernel,
    math::Vec3,
    topology::{
        brep::{p10::*, p3},
        brep_data::*,
        Brep,
    },
};
use std::collections::{HashMap, HashSet};

struct ShellReader<'a, 'b> {
    g: &'a Geometry<'b>,
    d: BrepData,
    vertices: HashMap<Id, u64>,
    edges: HashMap<Id, u64>,
    validate: bool,
    flux: f64,
    area: f64,
}

impl ShellReader<'_, '_> {
    fn vertex(&mut self, id: Id) -> R<u64> {
        if let Some(n) = self.vertices.get(&id) {
            return Ok(*n);
        }
        let n = self.d.vertices.len() as u64;
        self.d.vertices.push(VertexData {
            point: self.g.vertex(id)?,
            zone_tol_3d: self.g.working_tolerance(),
            ..VertexData::zeroed()
        });
        self.vertices.insert(id, n);
        Ok(n)
    }
    fn edge(&mut self, k: &Kernel, id: Id) -> R<u64> {
        if let Some(n) = self.edges.get(&id) {
            return Ok(*n);
        }
        let a = self.g.file.fields(id, "EDGE_CURVE")?;
        let (start, end) = (self.vertex(a.at(1)?.id()?)?, self.vertex(a.at(2)?.id()?)?);
        let (curve, interval) = self
            .g
            .edge_curve(
                k,
                id,
                a.at(3)?.id()?,
                self.d.vertices[start as usize].point,
                self.d.vertices[end as usize].point,
                a.at(4)?.flag()?,
                start == end,
            )
            .map_err(|e| format!("edge #{id}: {e}"))?;
        let n = self.d.edges.len() as u64;
        self.d.curves_3d.push(Keyed {
            key: ObjectKey(2 * n + 1),
            object: curve,
        });
        self.d.edges.push(EdgeData {
            curve: n,
            interval,
            start_vertex: start,
            end_vertex: end,
            zone_tol_3d: self.g.working_tolerance(),
            ..EdgeData::zeroed()
        });
        self.edges.insert(id, n);
        Ok(n)
    }
    // A STEP cone may close its periodic patch with a vertex loop instead of a meridian.
    // The kernel needs both uses of the same meridian in the ring's loop to integrate it.
    fn apex_seam(&mut self, surface: Id, start: usize) -> R<()> {
        if !self.g.file.has(surface, "CONICAL_SURFACE") {
            return Ok(());
        }
        let loops = &self.d.loops[start..];
        let [ring, pole] = loops else { return Ok(()) };
        if ring.loop_type != 0 || pole.loop_type != 1 {
            return Ok(());
        }
        let va = pole.vertex;
        let end = self.d.vertices[va as usize].point;
        let eu = &self.d.edgeuses[ring.start_eu as usize];
        let e = &self.d.edges[eu.edge as usize];
        let vr = if eu.orientation != 0 {
            e.start_vertex
        } else {
            e.end_vertex
        };
        let pt = self.d.vertices[vr as usize].point;
        if pt.distance(end) <= self.g.tol {
            return Err("the conical rim meets its vertex loop".into());
        }
        self.d.loops.pop();
        self.d.loops[start].num_eu += 2;
        let curve = makepad_csg_brep::curve::curve::Curve::from(
            makepad_csg_brep::curve::line::Line::from_points(pt, end, 3),
        );
        let interval = curve.natural_interval();
        let ei = self.d.edges.len() as u64;
        self.d.curves_3d.push(Keyed {
            key: ObjectKey(2 * ei + 1),
            object: curve,
        });
        self.d.edges.push(EdgeData {
            curve: ei,
            interval,
            start_vertex: vr,
            end_vertex: va,
            prim_eu: self.d.edgeuses.len() as i64,
            zone_tol_3d: self.g.working_tolerance(),
            ..EdgeData::zeroed()
        });
        for orientation in [1, 0] {
            self.d.edgeuses.push(EuData {
                edge: ei,
                loop_: start as u64,
                orientation,
                uv_curve: 999_999,
                ..EuData::zeroed()
            })
        }
        Ok(())
    }

    fn face(
        &mut self,
        k: &Kernel,
        id: Id,
        inner: bool,
        uses: &mut HashMap<u64, [usize; 2]>,
    ) -> R<()> {
        let a = self.g.file.fields(id, "ADVANCED_FACE")?;
        let surface_id = a.at(2)?.id()?;
        let sense = a.at(3)?.flag()?;
        let bounds = a.at(1)?.ids()?;
        if bounds.is_empty() {
            return Err("face has no bounds".into());
        }
        if bounds
            .iter()
            .filter(|&&b| self.g.file.has(b, "FACE_OUTER_BOUND"))
            .count()
            > 1
        {
            return Err("a face has more than one outer bound".into());
        }
        let mut loops = Vec::with_capacity(bounds.len());
        for bound in bounds {
            let kind = self.g.file.kind(bound)?;
            if !matches!(kind, "FACE_OUTER_BOUND" | "FACE_BOUND") {
                return Err(format!("unsupported boundary {kind}"));
            }
            let b = self.g.file.fields(bound, kind)?;
            let l = b.at(1)?.id()?;
            loops.push((self.g.file.has(l, "VERTEX_LOOP"), kind != "FACE_OUTER_BOUND", l, b.at(2)?.flag()?));
        }
        // STEP bounds form a SET. The kernel needs the rim before a singular pole.
        loops.sort_unstable();
        let start_loop = self.d.loops.len();
        let mut points = Vec::<Vec3>::new();
        for (_, _, l, flag) in loops {
            if self.g.file.has(l, "VERTEX_LOOP") {
                let v = self.vertex(self.g.file.fields(l, "VERTEX_LOOP")?.at(1)?.id()?)?;
                let pt = self.d.vertices[v as usize].point;
                if let Ok(a) = self.g.file.fields(surface_id, "CONICAL_SURFACE") {
                    let f = self.g.frame(a.at(1)?.id()?)?;
                    let slope = (a.at(3)?.num()? * self.g.angle).tan();
                    let apex = f.o - f.z * (a.at(2)?.num()? * self.g.mm / slope);
                    if apex.distance(pt) > self.g.tol {
                        return Err("the cone's vertex loop lies away from its apex".into());
                    }
                }
                points.push(pt);
                self.d.loops.push(LoopData {
                    vertex: v,
                    loop_type: 1,
                    ..LoopData::zeroed()
                });
                continue;
            }
            let mut path = self.g.file.fields(l, "EDGE_LOOP")?.at(1)?.ids()?;
            if path.is_empty() {
                return Err(format!("empty edge loop #{l}"));
            }
            let backwards = flag != sense;
            if backwards {
                path.reverse()
            }
            let first_eu = self.d.edgeuses.len();
            let mut first = None;
            let mut last = None;
            for oe in path {
                let a = self.g.file.fields(oe, "ORIENTED_EDGE")?;
                let ei = self.edge(k, a.at(3)?.id()?)?;
                let forward = a.at(4)?.flag()? != backwards;
                uses.entry(ei).or_default()[usize::from(forward == sense)] += 1;
                let idx = self.d.edgeuses.len();
                let e = &mut self.d.edges[ei as usize];
                if uses[&ei].iter().sum::<usize>() == 1 {
                    e.prim_eu = if forward {
                        idx as i64
                    } else {
                        -(idx as i64) - 1
                    }
                }
                let (v, w) = if forward {
                    (e.start_vertex, e.end_vertex)
                } else {
                    (e.end_vertex, e.start_vertex)
                };
                if last.is_some_and(|v0| v0 != v) {
                    return Err(format!("disconnected boundary at oriented edge #{oe}"));
                }
                first.get_or_insert(v);
                last = Some(w);
                let curve = &self.d.curves_3d[e.curve as usize].object;
                // Bound the whole curve on an unbounded STEP plane or cone. Sampled extrema
                // can clip a planar arc when the kernel projects it onto the finite support.
                use makepad_csg_brep::curve::curve::CurveKind;
                match curve.kind() {
                    CurveKind::Ellipse(c) => {
                        let f = c.position();
                        let x = f.x_axis() * c.x_radius();
                        let y = f.y_axis() * c.y_radius();
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                points.push(f.origin() + x * a + y * b)
                            }
                        }
                    }
                    CurveKind::BSpline(c) => points.extend(c.control_polygon().msg()?.0),
                    _ => points.extend([
                        self.d.vertices[v as usize].point,
                        self.d.vertices[w as usize].point,
                    ]),
                }
                self.d.edgeuses.push(EuData {
                    edge: ei,
                    loop_: self.d.loops.len() as u64,
                    orientation: i32::from(forward),
                    uv_curve: 999_999,
                    ..EuData::zeroed()
                });
            }
            if first != last {
                return Err(format!("edge loop #{l} is open"));
            }
            self.d.loops.push(LoopData {
                start_eu: first_eu as u64,
                num_eu: (self.d.edgeuses.len() - first_eu) as u64,
                ..LoopData::zeroed()
            });
        }
        let s = self.g.surface(k, surface_id, &points)?;
        if self.validate {
            let origin = self
                .d
                .vertices
                .first()
                .ok_or("face without vertices")?
                .point;
            let (volume, area) = super::flux::face(
                k, self.g, surface_id, &s, &self.d, start_loop, sense, origin,
            )?;
            self.area += area;
            self.flux += if inner { -volume } else { volume };
        }
        self.apex_seam(surface_id, start_loop)?;
        let n = self.d.faces.len() as u64;
        let domain = s.natural_uv_domain_with_nurb(k).msg()?;
        self.d.surfaces.push(Keyed {
            key: ObjectKey(2 * n + 2),
            object: s,
        });
        self.d.faces.push(FaceData {
            surface: n,
            start_loop: start_loop as u64,
            num_loops: (self.d.loops.len() - start_loop) as u64,
            uv_domain: domain,
            zone_tol_3d: self.g.working_tolerance(),
            ..FaceData::zeroed()
        });
        self.d.faceuses.push(FaceuseData {
            face: n,
            orientation: i32::from(sense != inner),
            ..FaceuseData::zeroed()
        });
        Ok(())
    }
}

pub(super) fn build(
    k: &mut Kernel,
    g: &Geometry<'_>,
    id: Id,
    validate: bool,
) -> R<(Brep, (f64, f64))> {
    let voids = g.file.has(id, "BREP_WITH_VOIDS");
    let a = g.file.fields(
        id,
        if voids {
            "BREP_WITH_VOIDS"
        } else {
            "MANIFOLD_SOLID_BREP"
        },
    )?;
    // A complex instance stores inherited attributes in their defining components.
    let complex = g.file.row(id)?.len() > 1;
    let outer = if complex {
        g.file.fields(id, "MANIFOLD_SOLID_BREP")?.at(0)?.id()?
    } else {
        a.at(1)?.id()?
    };
    let mut shells = vec![outer];
    if voids {
        for o in a.at(if complex { 0 } else { 2 })?.ids()? {
            let f = g.file.fields(o, "ORIENTED_CLOSED_SHELL")?;
            let first = if g.file.row(o)?.len() > 1 { 0 } else { 2 };
            if f.at(first + 1)?.flag()? {
                return Err("a void shell must point into the void".into());
            }
            shells.push(f.at(first)?.id()?);
        }
    }
    if validate && shells.len() > 1 {
        verify_voids(k, g, &shells)?;
    }
    build_shells(k, g, &shells, validate)
}

// A closed, outward-pointing shell still cannot act as a void outside the material.
// Subtract each void from a separate copy of the solid and check it introduced exactly
// one cavity. Keep the original face and edge identities in the body we import.
fn verify_voids(k: &mut Kernel, g: &Geometry, shells: &[Id]) -> R<()> {
    use makepad_csg_brep_model::{ops, query};
    let (mut stock, _) = build_shells(k, g, &shells[..1], false)?;
    let (mut volume, mut area) = query::volume_area(k, &mut stock, 1e-9).msg()?;
    for (index, &id) in shells[1..].iter().enumerate() {
        let (mut cavity, _) = build_shells(k, g, &[id], false)?;
        let (v, a) = query::volume_area(k, &mut cavity, 1e-9).msg()?;
        volume -= v;
        area += a;
        stock = ops::boolean(k, ops::BoolMode::Difference, stock, cavity).map_err(|e| {
            format!("could not verify that void shell #{id} lies inside the solid: {e}")
        })?;
        let (left, surface) = query::volume_area(k, &mut stock, 1e-9).msg()?;
        let regions = stock
            .regions()
            .iter()
            .filter(|(_, r)| r.in_brep && r.is_void == 0)
            .map(|(_, r)| r.shells.len())
            .collect::<Vec<_>>();
        if regions != [index + 2]
            || (left - volume).abs() > volume.abs() * 1e-6
            || (surface - area).abs() > area.abs() * 1e-6
        {
            return Err(format!(
                "void shell #{id} touches or crosses another boundary or lies outside the solid"
            ));
        }
    }
    Ok(())
}

fn build_shells(
    k: &mut Kernel,
    g: &Geometry,
    shells: &[Id],
    validate: bool,
) -> R<(Brep, (f64, f64))> {
    let mut reader = ShellReader {
        g,
        d: BrepData::new(1, DataSourceType::Unknown),
        vertices: HashMap::new(),
        edges: HashMap::new(),
        validate,
        flux: 0.,
        area: 0.,
    };
    reader.d.zone_tol_3d = g.working_tolerance();
    reader.d.regions.push(RegionData {
        start_shell: 0,
        num_shells: shells.len() as u64,
        ..RegionData::zeroed()
    });
    for (i, &s) in shells.iter().enumerate() {
        let faces = g.file.fields(s, "CLOSED_SHELL")?.at(1)?.ids()?;
        if faces.is_empty() {
            return Err(format!("shell #{s} has no faces"));
        }
        let mut uses = HashMap::new();
        reader.d.shells.push(ShellData {
            faceuse_start: reader.d.faceuses.len() as u64,
            num_faceuses: faces.len() as u64,
            ..ShellData::zeroed()
        });
        let start_flux = reader.flux;
        let first_edge = reader.d.edges.len() as u64;
        let mut owners = HashMap::new();
        let mut adjacent = vec![Vec::new(); faces.len()];
        let mut unique = HashSet::new();
        for (index, face) in faces.into_iter().enumerate() {
            if !unique.insert(face) {
                return Err(format!("shell #{s} repeats face #{face}"));
            }
            let first_use = reader.d.edgeuses.len();
            reader
                .face(k, face, i != 0, &mut uses)
                .map_err(|e| format!("face #{face}: {e}"))?;
            for eu in &reader.d.edgeuses[first_use..] {
                if eu.edge < first_edge {
                    return Err(format!(
                        "face #{face} shares an edge between separate shells"
                    ));
                }
                if let Some(other) = owners.insert(eu.edge, index) {
                    adjacent[index].push(other);
                    adjacent[other].push(index);
                }
            }
        }
        let mut seen = vec![false; adjacent.len()];
        let mut pending = vec![0];
        while let Some(index) = pending.pop() {
            if !std::mem::replace(&mut seen[index], true) {
                pending.extend(&adjacent[index]);
            }
        }
        if seen.contains(&false) {
            return Err(format!(
                "shell #{s} has disconnected faces. Export separate closed solids."
            ));
        }
        if uses.values().any(|u| *u != [1, 1]) {
            return Err(format!("shell #{s} has an open or multiply used edge"));
        }
        if validate && (reader.flux - start_flux) * (if i == 0 { 1. } else { -1. }) <= 0. {
            return Err(format!("shell #{s} encloses no positive volume"));
        }
    }
    let mut body = Brep::new_with_infinite_region().msg()?;
    let mut store = AttributeStore::new();
    let mut records = Default::default();
    let mut env = TopologyEnv {
        all_attributes: &[],
        attributes: &mut store,
        key_of: &|e| p3::topology_ref(1, e),
        records: &mut records,
        next_key: 1,
    };
    make_topology_from_data(
        k,
        &mut body,
        &mut reader.d,
        &mut env,
        MakeTopologyOptions {
            healer_enabled: false,
            add_analytics: false,
            force_same_tol: true,
            ..Default::default()
        },
    )
    .msg()?;
    Ok((body, (reader.flux, reader.area)))
}
