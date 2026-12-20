fn landing(d:&mut Document,r:u64,at:P3,kind:&str)->u64{
 let m=mesh_ok(d,r);
 let i=m.face_at(at,UP).unwrap() as usize;
 let (hit,mut n)=m.anchored_hole_entry(m.face_name(i).unwrap(),FacePick{point:at,normal:UP}).unwrap();
 let id=d.hole(r,2.,Some(2.),hit).unwrap();
 if kind=="centre"{let hp=HolePlacement::new(&m,solid_engine::placement_matrix([0.;3],[0.;3]),hit,Some(&n)).unwrap();
 let (p,q)=hp.centred().unwrap();d.set_hole_pick(id,p);n=q;}
 if kind=="edges"{
 let hp=HolePlacement::new(&m,solid_engine::placement_matrix([0.;3],[0.;3]),hit,Some(&n)).unwrap();
 let a=if at[1]>20.{-45.}else{0.};
 let edges=[[5.,0.,0.],[0.,5.,0.]].map(|q|{let v=turn_z(q,a);let p=std::array::from_fn(|j|at[j]+v[j]);hp.edge_at(m.edge_at(p).unwrap() as usize,p).unwrap()});
 let (p,q)=hp.from_edges(&edges).unwrap();d.set_hole_pick(id,p);d.set_pick_names(id,q);return id;
 }
 if kind=="offset"{n.set_offset([1.,0.]);}
 d.set_pick_names(id,vec![Some(n)]);id
}
fn radial(d:&mut Document,r:u64,z:f64,upper:bool,dist:f64)->u64{
 let m=mesh_ok(d,r);let point=[5.,0.,z];let normal=[1.,0.,0.];
 let fi=m.face_at(point,normal).unwrap();
 let mut pick=m.cylinder_hole_pick(MeshHit{part:MeshPart::Face(fi),point,normal}).unwrap().unwrap();
 pick.location.upper=upper;pick.location.from_end=dist;
 d.hole_on_cylinder(r,pick,2.).unwrap()
}
fn cyl()->(Document,u64){
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
 d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:5.}).unwrap();
 let c=d.extrude(s,10.).unwrap();(d,c)
}
#[derive(Clone, Copy, Debug)]
enum RowKind {
    Sketch,
    Hole,
    Plane,
    Extrude,
    Cut,
}
const ROWS: [RowKind; 5] = [RowKind::Sketch, RowKind::Hole, RowKind::Plane, RowKind::Extrude, RowKind::Cut];

impl RowKind {
    fn make_on(self, d: &mut Document, body: ItemId, m: &Mesh, at: P3, normal: P3) -> ItemId {
        let face = m.face_at(at, normal).expect("face_at") as usize;
        if matches!(self, Self::Hole) {
            let (hit, name) = m
                .anchored_hole_entry(
                    m.face_name(face).expect("face_name"),
                    FacePick { point: at, normal },
                )
                .expect("anchored_hole_entry");
            let h = d.hole(body, 2., Some(2.), hit).expect("hole");
            d.set_pick_names(h, vec![Some(name)]);
            return h;
        }
        let (name, grid, plane) = m.sketch_support(face).expect("sketch_support");
        let frame = m.resolve_sketch_plane(&name, &grid, plane).expect("resolve_sketch_plane");
        let (u, v, _) = frame.axes();
        let center = [u, v].map(|axis| (0..3).map(|j| axis[j] * (at[j] - frame.position[j])).sum());
        let s = if matches!(self, Self::Plane) {
            let reference = ReferencePlane {
                support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }),
                offset: 3.,
            };
            let id = d.add_reference_plane(reference, vec![name]).expect("add_reference_plane");
            d.add_sketch_on_plane(id).expect("add_sketch_on_plane")
        } else {
            let s = d.add_sketch(plane);
            d.attach_sketch(s, body, name, grid, plane, (frame.position, frame.rotation))
                .expect("attach_sketch");
            s
        };
        d.try_sketch_add(s, Outline::Rect { center, size: [1.; 2] }).expect("rect");
        match self {
            Self::Cut => d.extrude_on_body(CombineMode::Cut, body, s, -2.).unwrap().0,
            Self::Extrude => d.extrude_on_body(CombineMode::Union, body, s, 2.).unwrap().0,
            Self::Plane | Self::Sketch => d.extrude(s, 2.).unwrap(),
            Self::Hole => unreachable!(),
        }
    }

    fn expected_dv_and_shift(self) -> (f64, f64) {
        match self {
            Self::Sketch | Self::Extrude => (2., 1.),
            Self::Plane => (2., 4.),
            Self::Hole => (-2. * PI, -1.),
            Self::Cut => (-2., -1.),
        }
    }

    fn verify(self, d: &Document, body: ItemId, root: ItemId, at: P3, normal: P3) -> Result<(f64, P3), String> {
        let (after, faults) = build_all(d, root)?;
        if !faults.is_empty() {
            return Err(format!("FAULTS {:?}", faults));
        }
        if !after.exact {
            return Err("NOT_EXACT".into());
        }
        let (bv, bc) = if matches!(self, Self::Sketch | Self::Plane) {
            (0., [0.; 3])
        } else {
            let (bm, bfaults) = build_all(d, body)?;
            if !bfaults.is_empty() {
                return Err(format!("BASE_FAULTS {:?}", bfaults));
            }
            (bm.volume, bm.centre)
        };
        let (exp_dv, shift) = self.expected_dv_and_shift();
        let dv = after.volume - bv;
        if (dv - exp_dv).abs() > 1e-4 {
            return Err(format!("DV_MISMATCH got={dv:.6} exp={exp_dv:.6}"));
        }
        let actual: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - bv * bc[i]) / dv);
        let expected: P3 = [0, 1, 2].map(|i| at[i] + shift * normal[i]);
        let err = [0, 1, 2].map(|i| (actual[i] - expected[i]).abs()).into_iter().fold(0., f64::max);
        if err > 0.002 {
            return Err(format!("POS_MISMATCH got={actual:?} exp={expected:?} err={err:.6}"));
        }
        Ok((after.volume, actual))
    }
}

fn turn_z(p: P3, deg: f64) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}


fn states(label:&str,kind:&str,mut d:Document,r:u64,h:u64,from:P3,to:P3,edit:&dyn Fn(&mut Document)->bool){
 let made=d.to_json();
 let emit=|state:&str,d:&Document,p:P3|{
 let base=if kind=="Plane"||kind=="Sketch"{None}else{Some(r)};
 let a=measure_doc(d,base,h);
 println!("{label}\tcopy\t{kind}\t{state}\t{p:?}\t{a}");
 };
 assert!(edit(&mut d));emit("edit",&d,to);
 let re=Document::from_json(&d.to_json()).unwrap();assert_eq!(d.to_json(),re.to_json());emit("reopen",&re,to);
 assert!(d.undo());assert_eq!(d.to_json(),made);emit("undo",&d,from);
 assert!(d.redo());emit("redo",&d,to);
}
fn main(){
 let check_case=|label:&str, seed:&Document,r:u64,from:P3,to:P3,normal:P3,edit:&dyn Fn(&mut Document)->bool|{
 let m=mesh_ok(seed,r);
 for k in ["anchor","centre","offset","edges","Sketch","Plane","Extrude","Cut","UpToFace"]{
 let mut d=Document::from_json(&seed.to_json()).unwrap();
 let h=if k=="UpToFace"{
 let name=m.face_name(m.face_at(from,UP).unwrap() as usize).unwrap().clone();
 let s=d.add_sketch_placed(Plane::Xy,[0.,0.,10.],[0.;3]).unwrap();
 d.try_sketch_add(s,Outline::Rect{center:[30.,35.],size:[1.,1.]}).unwrap();
 let id=d.extrude_on_body(CombineMode::Union,r,s,2.).unwrap().0;
 d.set_extrusion_end(id,ExtrusionEnd::UpToFace,Some(name)).unwrap(); id
 }else if let Some(row)=ROWS.iter().find(|v|format!("{v:?}")==k){
 row.make_on(&mut d,r,&m,from,normal)
 }else{landing(&mut d,r,from,k)};
 let adjust=|mut p:P3,edited:bool|{
 if k=="UpToFace"{return [30.,35.,15.]}
 p[2]+=match k{"Sketch"|"Extrude"=>1.,"Plane"=>4.,_=>-1.};
 if k=="offset"{
 let v=if label.starts_with("circ"){turn_z([1.,0.,0.],if edited{80.}else{90.})}
 else if label.contains("of_circ"){turn_z([1.,0.,0.],if edited{-22.5}else{-45.})}
 else if label.contains("mirror"){[-1.,0.,0.]}else{[1.,0.,0.]};
 for j in 0..2{p[j]+=v[j];}
 }
 p};
 states(label,k,d,r,h,adjust(from,false),adjust(to,true),edit);
 }
 };
    // 1. Linear 1D: apart (spacing=20, count=3) -> fuse (spacing=10) & overlap (spacing=8)
    for (pitch, tag) in [(10., "fuse"), (8., "overlap")] {
        for copy_idx in [1u32, 2u32] {
            let (mut d, b, _) = plate_with_boss(false);
            let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
            let from = [-20. + 20. * f64::from(copy_idx), -15., 20.];
            let to = [-20. + pitch * f64::from(copy_idx), -15., 20.];
            check_case(&format!("lin1d_{tag}_c{copy_idx}"), &d, r, from, to, UP, &|doc| {
                doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: pitch, count: 3 })
            });
        }
    }

    // 2. Linear 2D (grid): apart (20,20, 2x2) -> fuse both (10,10), overlap both (8,8), fuse X only (10,20)
    for (sx, sy, tag) in [(10., 10., "fuse2d"), (8., 8., "overlap2d"), (10., 20., "fusex_only")] {
        for (ix, iy) in [(1, 0), (0, 1), (1, 1)] {
            let (mut d, b, _) = plate_with_boss(false);
            let grid = |px, py| PatternKind::LinearGrid {
                axis: Some(Axis::X),
                spacing: px,
                count: 2,
                second: PatternDirection { axis: Axis::Y, spacing: py, count: 2 },
            };
            let r = d.pattern(b, grid(20., 20.)).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
            let from = [-20. + 20. * f64::from(ix), -15. + 20. * f64::from(iy), 20.];
            let to = [-20. + sx * f64::from(ix), -15. + sy * f64::from(iy), 20.];
            check_case(&format!("lin2d_{tag}_r{iy}c{ix}"), &d, r, from, to, UP, &|doc| {
                doc.set_pattern(r, grid(sx, sy))
            });
        }
    }

    // 3. Nested: Linear (inner, X spacing 20 -> 10) inside Mirror (outer, YZ offset 0 keep=true)
    // Wait: inner bosses at -20, 0 -> mirror across x=25 puts copies at 70, 50 (no, keep inside 100x100 plate: [-50, 50]!)
    // Use boss at (-35, -15), inner Linear X count 2 spacing 15 (apart: -35, -20; fuse: spacing 10 -> -35, -25),
    // outer Mirror YZ at offset=0 (apart: +35, +20; if offset=-20 -> inner fuse + outer fuse all 4!)
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Yz, 0., true, false).unwrap();
        // Copy (inner=1, outer=1): inner=1 is at x=-20, mirrored across x=0 is at x=+20!
        // 3a: fuse inner only (spacing 15 -> 10): inner=1 moves to x=-25, mirrored across x=0 is x=+25
        check_case("nest_mirror_of_lin_inner_join", &seed, outer, [20., -15., 20.], [25., -15., 20.], UP, &|doc| {
            doc.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 })
        });
        // 3b: fuse outer only (mirror plane 0 -> -15, inner=1 at -20 mirrors to -10, touching -20 at -15!)
        check_case("nest_mirror_of_lin_outer_join", &seed, outer, [20., -15., 20.], [-10., -15., 20.], UP, &|doc| {
            doc.set_mirror(outer, Plane3::Yz, -15., true)
        });
        // 3c: fuse BOTH inner AND outer (spacing 15->10 AND mirror 0->-20: inner bosses at -35,-25 -> mirror across -20 -> -15,-5 -> ALL FOUR FUSE!)
        check_case("nest_mirror_of_lin_both_join", &seed, outer, [20., -15., 20.], [-15., -15., 20.], UP, &|doc| {
            doc.begin_group();
            let a = doc.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 });
            let b = doc.set_mirror(outer, Plane3::Yz, -20., true);
            doc.end_group();
            a && b
        });
    }

    // 4. Nested: Mirror (inner, YZ offset=-15 keep=false) inside Linear (outer, X spacing 25 -> 20 or 10)
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.mirror_with_mode(b, Plane3::Yz, -30., false, false).unwrap(); // copy at -25
        let outer = seed.pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        if seed.item(outer).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(outer, false)); }
        // (inner=1, outer=1) is at -25 + 25 = 0!
        // 4a: tick inner keep=true (bosses at -35,-25 fused, and -10,0 fused; outer still apart)
        check_case("nest_lin_of_mirror_inner_join", &seed, outer, [0., -15., 20.], [0., -15., 20.], UP, &|doc| {
            doc.set_mirror(inner, Plane3::Yz, -30., true)
        });
        // 4b: tick inner keep=true AND outer spacing 25->20 (bosses at -35,-25 and -15,-5 -> ALL FOUR FUSE!)
        check_case("nest_lin_of_mirror_both_join", &seed, outer, [0., -15., 20.], [-5., -15., 20.], UP, &|doc| {
            doc.begin_group();
            let a = doc.set_mirror(inner, Plane3::Yz, -30., true);
            let b = doc.set_pattern(outer, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 });
            doc.end_group();
            a && b
        });
    }

    // 5. Nested: Circular (inner, 90 deg, count 2 -> 45 deg, count 3) inside Mirror (outer, XZ plane y=0 -> copy at y=+15/+20!)
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let inner = seed.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 45., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Xz, 0., true, false).unwrap();
        let p_in = turn_z([-20., -15., 20.], 45.);
        let from = [p_in[0], -p_in[1], 20.]; // mirrored across y=0
        let p_to = turn_z([-20., -15., 20.], 22.5);
        let to = [p_to[0], -p_to[1], 20.];
        check_case("nest_mirror_of_circ_inner_join", &seed, outer, from, to, UP, &|doc| {
            doc.set_pattern(inner, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 45., count: 3 })
        });
    }


 for off in [-15.,-17.]{
 let (mut d,b,_)=plate_with_boss(false);
 let r=d.mirror_with_mode(b,Plane3::Yz,off,false,false).unwrap();
 let p=[20.+2.*off,-15.,20.];
 check_case(&format!("mirror{off}"),&d,r,p,p,UP,&|d|d.set_mirror(r,Plane3::Yz,off,true));
 }
 for picked in [false,true]{
 let (mut d,b,_)=plate_with_boss(true);
 let pat=|angle|if picked{PatternKind::CircularPick{angle,count:4}}else{PatternKind::Circular{axis:Axis::Z,center:[0.;3],angle,count:4}};
 let r=if picked{let m=mesh_ok(&d,b);let f=m.face_at([5.,0.,15.],[1.,0.,0.]).unwrap();d.pattern_about_pick(b,90.,4,m.face_name(f as usize).unwrap().clone()).unwrap()}else{d.pattern(b,pat(90.)).unwrap()};
 if d.item(r).unwrap().kind.whole_body()==Some(true){d.set_whole_body(r,false);}
 check_case(&format!("circ{picked}"),&d,r,[15.,-20.,20.],turn_z([-20.,-15.,20.],80.),UP,&|d|d.set_pattern(r,pat(80.)));
 }
 for spacing in [10.,8.]{for (n,i) in [(2,1),(3,1),(3,2)]{for upper in [false,true]{
 let(mut d,b)=cyl();let pat=|spacing|PatternKind::Linear{axis:Axis::Z,count:n,spacing};
 let r=d.pattern(b,pat(20.)).unwrap();let z=if upper{7.}else{5.};
 let h=radial(&mut d,r,20.*i as f64+z,upper,if upper{3.}else{5.});
 states(&format!("axial{n}-{i}-{spacing}"),if upper{"upper"}else{"lower"},d,r,h,[0.,0.,20.*i as f64+z],[0.,0.,spacing*i as f64+z],&|d|d.set_pattern(r,pat(spacing)));
 }}}
 for off in [10.,8.]{for upper in [false,true]{
 let(mut d,b)=cyl();let r=d.mirror_with_mode(b,Plane3::Xy,off,false,true).unwrap();
 let h=radial(&mut d,r,2.*off-5.,upper,3.);
 let p=[0.,0.,2.*off-if upper{7.}else{3.}];
 states(&format!("zmirror{off}"),if upper{"upper"}else{"lower"},d,r,h,p,p,&|d|d.set_mirror(r,Plane3::Xy,off,true));
 }}
}
