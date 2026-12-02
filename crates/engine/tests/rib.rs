use solid_engine::*;

fn stock(base: f64, wall: f64) -> Solid {
    let corners = [[60., 0.], [60., base], [6., base], [6., wall], [0., wall]];
    Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: corners.into_iter().map(|to| Segment::Line { to }).collect(),
            }],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    }
}

fn rib(stock: Solid, points: &[P2], flipped: bool) -> Solid {
    Solid::Rib {
        solid: Box::new(stock),
        path: Box::new(SweepPath {
            frame: SketchFrame {
                plane: Plane::Xy,
                position: [0., 0., 30.],
                rotation: [0.; 3],
            },
            start: points[0],
            segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
            closed: false,
        }),
        thickness: 6.,
        flipped,
        include_stock: true,
    }
}

#[test]
fn gusset_closes_at_both_faces_again_after_the_bracket_changes() {
    let mut engine = MeshEngine::new();
    for (base, wall) in [(6., 60.), (8., 80.)] {
        let expected = 80. * (60. * base + 6. * (wall - base)) + 3. * (36. - base) * (36. - base);
        for line in [
            [[6., 36.], [36., 6.]],
            [[10., 32.], [30., 12.]],
            [[36., 6.], [6., 36.]],
        ] {
            let m = engine.build(&rib(stock(base, wall), &line, false)).unwrap();
            assert!(
                m.exact && (m.volume - expected).abs() < 0.0005,
                "{} vs {expected}",
                m.volume
            );
        }
    }
}

#[test]
fn bent_chain_adds_its_polygon_and_an_open_end_names_the_problem() {
    let mut engine = MeshEngine::new();
    let m = engine
        .build(&rib(stock(6., 60.), &[[6., 36.], [21., 31.], [36., 6.]], false))
        .unwrap();
    assert!(
        m.exact && (m.volume - (80. * 684. + 6. * 600.)).abs() < 0.0005,
        "{}",
        m.volume
    );
    for (line, flip, cause) in [
        ([[6., 36.], [36., 38.]], false, FeatureRefusal::RibLastEndOpen),
        ([[36., 38.], [6., 36.]], false, FeatureRefusal::RibFirstEndOpen),
        ([[6., 36.], [36., 6.]], true, FeatureRefusal::RibOpenSide),
    ] {
        let error = engine.build(&rib(stock(6., 60.), &line, flip)).unwrap_err();
        assert_eq!(error.feature_refusal(), Some(cause));
        assert_eq!(error.message, cause.message());
    }
}

#[test]
fn flipping_a_line_in_a_rectangular_aperture_fills_the_other_pocket() {
    let profile = Profile {
        outlines: vec![
            Outline::Rect {
                center: [0., 0.],
                size: [60., 60.],
            },
            Outline::Rect {
                center: [0., 0.],
                size: [40., 40.],
            },
        ],
    };
    let stock = Solid::Extrude {
        profile,
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    for height in [-5., 5.] {
        for (flipped, width) in [(false, 20. - height), (true, 20. + height)] {
            let m = MeshEngine::new()
                .build(&rib(stock.clone(), &[[-20., height], [20., height]], flipped))
                .unwrap();
            assert!(
                m.exact && (m.volume - (80. * 2000. + 6. * width * 40.)).abs() < 0.0005,
                "{}",
                m.volume
            );
        }
    }
}

#[test]
fn a_drilled_bracket_still_has_exact_planar_rib_contacts() {
    let stock = Solid::Hole {
        solid: Box::new(stock(6., 60.)),
        diameter: 4.,
        depth: None,
        shape: Default::default(),
        at: FacePick {
            point: [50., 6., 30.],
            normal: [0., 1., 0.],
        },
    };
    let m = MeshEngine::new()
        .build(&rib(stock, &[[6., 36.], [36., 6.]], false))
        .unwrap();
    let expected = 80. * 684. + 2700. - std::f64::consts::PI * 4. * 6.;
    assert!(
        m.exact && (m.volume - expected).abs() < 0.0005,
        "{:?}",
        m.approximation_reason()
    );
}

#[test]
fn a_centred_rib_on_an_end_face_joins_across_the_inside_half_its_thickness() {
    let mut recipe = rib(stock(6., 60.), &[[6., 36.], [36., 6.]], false);
    let Solid::Rib { path, .. } = &mut recipe else {
        unreachable!()
    };
    path.frame.position[2] = 40.;
    let m = MeshEngine::new().build(&recipe).unwrap();
    assert!(m.exact && (m.volume - (80. * 684. + 2700.)).abs() < 0.0005);
    assert!((m.max[2] - 43.).abs() < 1e-5);
}

#[test]
fn a_curved_contact_keeps_its_fallback_reason_through_step_omission() {
    let stock = Solid::Extrude {
        profile: Profile {
            outlines: vec![
                Outline::Rect { center: [0.; 2], size: [60.; 2] },
                Outline::Circle { center: [0.; 2], radius: 20. },
            ],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    let direct = rib(stock.clone(), &[[-10., 3.], [10., 3.]], false);
    let m = MeshEngine::new().build(&direct).unwrap();
    let cap = 400. * (3_f64 / 20.).acos() - 3. * 391_f64.sqrt();
    let expected = 80.*(3600.-400.*std::f64::consts::PI) + 6.*cap;
    assert!(m.exact && (m.volume-expected).abs()<0.0005, "{}", m.volume);
    // The bent border still needs a tessellated section on a curved wall.
    let rib = rib(stock, &[[-10., 3.], [0., 7.], [10., 3.]], false);
    let mesh = MeshEngine::new().build(&rib).unwrap();
    let reason = "a curved Rib contact requires a tessellated section";
    assert!(!mesh.exact);
    assert_eq!(mesh.approximation_reason(), Some(reason));
    let result = StepFile::default().add("Rib", &rib, [0.; 3], [0.; 3]);
    assert!(matches!(result, Err(StepError::Omitted(StepOmission::Approximate(why))) if why == reason));
}

#[test]
fn a_rib_contacts_both_walls_between_the_middle_and_ends_of_its_thickness() {
    let mut engine = MeshEngine::new();
    let line = [[6.,36.],[36.,6.]];
    for (x,y,dz,vertical,under_rib) in [
        (22.,6.,1.5,false,true), (22.,6.,-1.5,false,true), (6.,22.,1.5,true,true),
        (50.,6.,1.5,false,false), (22.,6.,4.5,false,false),
    ] {
        let notch=Solid::Placed {
            solid:Box::new(Solid::Box {size:if vertical {[10.,7.5,0.8]} else {[7.5,10.,0.8]}}),
            position:[x,y,30.+dz],rotation:[0.;3],
        };
        let notched=Solid::Boolean {mode:BoolMode::Difference,a:Box::new(stock(6.,60.)),tools:vec![notch]};
        let base=engine.build(&notched).unwrap();
        assert!(base.exact && (base.volume-(54720.-30.)).abs()<0.0005);
        let recipe=rib(notched,&line,false);
        if under_rib {
            for result in [engine.build(&recipe),MeshEngine::mesh_only().build(&recipe)] {
                match result {
                    Ok(m)=>panic!("accepted a notch at ({x},{y},{dz}): {:.3} mm3",m.volume),
                    Err(e)=>assert_eq!(e.feature_refusal(),Some(FeatureRefusal::RibWallsChange),"{e:?}"),
                }
            }
        } else {
            let mesh=engine.build(&recipe).unwrap();
            assert!(mesh.exact && (mesh.volume-57390.).abs()<0.0005);
        }
    }
}

#[test]
fn a_round_notch_grazing_the_contact_corner_cannot_hide_between_chords() {
    let degrees=23_f64;
    let (s,c)=degrees.to_radians().sin_cos();
    let turn=|[x,y,z]:P3| [c*x+s*z,y,c*z-s*x];
    for (distance,crosses) in [(0.9999,true),(1.01,false)] {
        // The closest point on the true rim is between two display vertices.
        // Its entire diameter falls between the rib's middle and its end.
        let at=FacePick {point:turn([36.+distance,6.,31.5]),normal:[0.,1.,0.]};
        let stock=Solid::Placed {solid:Box::new(stock(6.,60.)),position:[0.;3],rotation:[0.,degrees,0.]};
        let base=Solid::Hole {solid:Box::new(stock),diameter:2.,depth:None,shape:HoleShape::Straight,at};
        let mut recipe=rib(base,&[[6.,36.],[36.,6.]],false);
        if let Solid::Rib{path,..}=&mut recipe {
            path.frame.position=turn(path.frame.position);
            path.frame.rotation=[0.,degrees,0.];
        }
        let result=MeshEngine::new().build(&recipe);
        if crosses {
            assert!(matches!(&result,Err(e) if e.feature_refusal()==Some(FeatureRefusal::RibWallsChange)), "{:?}",result.as_ref().map(|m|(m.exact,m.volume,m.approximation_reason())));
        } else {
            let mesh=result.unwrap();
            assert!(mesh.exact && (mesh.volume-(57420.-6.*std::f64::consts::PI)).abs()<0.0005,"{:?}",mesh.approximation_reason());
        }
    }
}

#[test]
fn both_ends_on_one_flat_wall_enclose_a_rib_in_either_drawing_direction() {
    for chain in [[[11.,6.],[15.,10.],[20.,6.]],[[20.,6.],[15.,10.],[11.,6.]]] {
        let recipe=rib(stock(6.,60.),&chain,false);
        let mesh=MeshEngine::new().build(&recipe).unwrap();
        assert!(mesh.exact && (mesh.volume-(54720.+108.)).abs()<0.0005);
        let preview=MeshEngine::mesh_only().build(&recipe).unwrap();
        assert!((preview.volume-(54720.+108.)).abs()<0.0005);
        let opposite=rib(stock(6.,60.),&chain,true);
        assert_eq!(MeshEngine::new().build(&opposite).unwrap_err().feature_refusal(),Some(FeatureRefusal::RibOpenSide));
    }
    // The same pair of contacts inside an aperture can close either walk around the ring.
    let window=Solid::Extrude {profile:Profile {outlines:vec![
        Outline::Rect{center:[0.;2],size:[60.;2]}, Outline::Rect{center:[0.;2],size:[40.;2]}]},
        plane:Plane::Xy,height:80.,both:true};
    let mut volumes=[false,true].map(|flip| {
        let m=MeshEngine::new().build(&rib(window.clone(),&[[-7.,20.],[-3.,16.],[2.,20.]],flip)).unwrap();
        assert!(m.exact);m.volume
    });
    volumes.sort_by(f64::total_cmp);
    for (actual,pocket) in volumes.into_iter().zip([18.,1600.-18.]) {
        assert!((actual-(160000.+6.*pocket)).abs()<0.0005,"{actual:.3}");
    }
}

fn rounded_corner(radius: f64) -> Solid {
    Solid::Fillet { solid: Box::new(stock(6.,60.)), radius, edges: vec![[6.,6.,0.]] }
}

#[test]
fn a_gusset_fills_only_the_air_above_the_inside_fillet() {
    use std::f64::consts::PI;
    for radius in [2.,5.,10.] {
        let recipe=rib(rounded_corner(radius),&[[6.,36.],[36.,6.]],false);
        let filled=radius*radius*(1.-PI/4.);
        let expected=80.*(684.+filled)+6.*(450.-filled);
        let mesh=MeshEngine::new().build(&recipe).unwrap();
        assert!(mesh.exact && (mesh.volume-expected).abs()<0.0005,
            "R{radius}: {} vs {expected}, {:?}",mesh.volume,mesh.approximation_reason());
        if radius==5. {
            let mut file=StepFile::default();
            file.add("Bracket",&recipe,[0.;3],[0.;3]).unwrap();
            let imported=import_step(&String::from_utf8(file.finish().unwrap()).unwrap()).unwrap();
            assert!(imported.omitted.is_empty() && imported.bodies.len()==1);
            assert!((imported.bodies[0].1.volume()-expected).abs()<0.0005);
        }
    }
}

#[test]
fn both_rib_ends_can_land_on_the_round_itself() {
    let r=10.;
    let (s,c)=15_f64.to_radians().sin_cos();
    let a=6.+r*(1.-c);
    let b=6.+r*(1.-s);
    let theta=60_f64.to_radians();
    let expected=80.*(684.+r*r*(1.-std::f64::consts::PI/4.))+3.*r*r*(theta-theta.sin());
    let mesh=MeshEngine::new().build(&rib(rounded_corner(r),&[[a,b],[b,a]],false)).unwrap();
    assert!(mesh.exact && (mesh.volume-expected).abs()<0.0005,"{} vs {expected}, {:?}",mesh.volume,mesh.approximation_reason());
}

#[test]
fn a_gusset_meets_the_cylinder_across_its_full_width() {
    let place=|s,p|Solid::Placed{solid:Box::new(s),position:p,rotation:[0.;3]};
    let plate=place(Solid::Box{size:[80.,6.,80.]},[0.,3.,30.]);
    let boss=place(Solid::Cylinder{radius:10.,top_radius:10.,height:30.},[0.,21.,30.]);
    let stock=Solid::Boolean{mode:BoolMode::Union,a:Box::new(plate),tools:vec![boss]};
    let recipe=rib(stock,&[[10.,20.],[24.,6.]],false);
    let expected=38400.+3000.*std::f64::consts::PI
        +(6.*(24.*24.+100.)-18.-48.*(3.*91_f64.sqrt()+100.*0.3_f64.asin()))/2.;
    let mesh=MeshEngine::new().build(&recipe).unwrap();
    assert!(mesh.exact && (mesh.volume-expected).abs()<0.0005, "{} vs {expected}, {:?}",mesh.volume,mesh.approximation_reason());
}

#[test]
fn a_rib_across_a_chamfer_subtracts_the_bevel_from_the_triangle() {
    let shape=Solid::Chamfer{solid:Box::new(stock(6.,60.)),size:5.,edges:vec![[6.,6.,0.]]};
    let m=MeshEngine::new().build(&rib(shape,&[[6.,36.],[36.,6.]],false)).unwrap();
    let filled=5.*5./2.;
    let expected=80.*(684.+filled)+6.*(450.-filled);
    assert!(m.exact && (m.volume-expected).abs()<0.0005,"{} vs {expected}",m.volume);
}

#[test]
fn the_sloped_face_of_a_drafted_wall_trims_a_gusset() {
    // A wall drafted in section, from 6 mm thick at y=6 to 3 at y=60.
    let mut shape=stock(6.,60.);
    let Solid::Extrude{profile,..}=&mut shape else {unreachable!()};
    let Outline::Path{segments,..}=&mut profile.outlines[0] else {unreachable!()};
    segments[3]=Segment::Line{to:[3.,60.]};
    let m=MeshEngine::new().build(&rib(shape,&[[4.5,33.],[36.,6.]],false)).unwrap();
    let expected=80.*(360.+54.*4.5)+6.*30.*27./2.;
    assert!(m.exact && (m.volume-expected).abs()<0.0005,"{} vs {expected}",m.volume);
}

#[test]
fn a_notch_under_a_filleted_gusset_between_the_two_end_planes_is_still_refused() {
    let notch=Solid::Placed{solid:Box::new(Solid::Box{size:[4.,10.,0.8]}),position:[23.,6.,31.5],rotation:[0.;3]};
    let stock=Solid::Boolean{mode:BoolMode::Difference,a:Box::new(rounded_corner(5.)),tools:vec![notch]};
    let shape=rib(stock,&[[6.,36.],[36.,6.]],false);
    let result=MeshEngine::new().build(&shape);
    assert!(matches!(result,Err(ref e) if e.feature_refusal()==Some(FeatureRefusal::RibWallsChange)),"{:?}",result.as_ref().map(|m|(m.exact,m.volume)));
}

#[test]
fn a_bent_approximate_rib_keeps_references_on_the_original_plate() {
    let mut tag=NodeTag::new(1,"Extrude 1");
    tag.curves=(1..=6).map(|n|(n,format!("Line {n}"))).collect();
    let stock=Solid::Fillet{solid:Box::new(stock(6.,60.).tagged(tag)),radius:5.,edges:vec![[6.,6.,0.]]}.tagged(NodeTag::new(2,"Fillet 1"));
    let shape=rib(stock,&[[6.,36.],[20.,25.],[36.,6.]],false).tagged(NodeTag::new(3,"Bent rib"));
    let mut engine=MeshEngine::new();
    let mesh=engine.build(&shape).unwrap();
    assert!(!mesh.exact);
    let at=FacePick{point:[40.,0.,-10.],normal:[0.,-1.,0.]};
    let face=mesh.face_at(at.point,at.normal).unwrap() as usize;
    let (name,grid,plane)=mesh.sketch_support(face).expect("the untouched underside has an exact parent");
    let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let projected=mesh.project_edges(&name,frame).unwrap();
    let hole=HolePlacement::new(&mesh,placement_matrix([0.;3],[0.;3]),at,Some(&name)).unwrap();
    let mut edges=Vec::new();
    for p in [[60.,0.,0.],[30.,0.,-40.]] {
        let idx=mesh.edge_at(p).unwrap() as usize;
        let edge=hole.edge_at(idx,p).expect("surviving straight plate edge");
        assert!(projected.iter().any(|e| e.name.faces==edge.faces));
        edges.push(edge);
    }
    let (picked,names)=hole.from_edges(&[edges.remove(0),edges.remove(0)]).unwrap();
    for i in 0..3 {assert!((picked.point[i]-at.point[i]).abs()<1e-6);}
    let mut drilled=NodeTag::new(4,"Hole"); drilled.picks=names;
    // The document wraps every modifier input in its item placement, even at the origin.
    let placed=Solid::Placed{solid:Box::new(shape.clone()),position:[0.;3],rotation:[0.;3]};
    let cut=Solid::Hole{solid:Box::new(placed),at,diameter:3.,depth:Some(2.),shape:Default::default()}.tagged(drilled);
    let result=engine.build(&cut).unwrap();
    assert!(!result.exact && (mesh.volume-result.volume-4.5*std::f64::consts::PI).abs()<0.1);
    // This cap was made by the approximate feature. It has no exact parent.
    let cap=mesh.face_at([20.,17.,33.],[0.,0.,1.]).unwrap() as usize;
    assert!(mesh.sketch_support(cap).is_none());
    assert!(matches!(StepFile::default().add("Gusset",&shape,[0.;3],[0.;3]),Err(StepError::Omitted(_))));
}

#[test]
fn a_gusset_conforms_to_a_drafted_circular_extrusion() {
    let placed=|s,p|Solid::Placed{solid:Box::new(s),position:p,rotation:[0.;3]};
    let plate=placed(Solid::Box{size:[80.,6.,80.]},[0.,3.,30.]);
    let boss=placed(Solid::DraftedExtrude{profile:Profile{outlines:vec![Outline::Circle{center:[0.;2],radius:10.}]},plane:Plane::Xz,height:30.,both:false,draft:0.1_f64.atan().to_degrees()},[0.,6.,30.]);
    let stock=Solid::Boolean{mode:BoolMode::Union,a:Box::new(plate),tools:vec![boss]};
    let m=MeshEngine::new().build(&rib(stock,&[[10.,20.],[24.,6.]],false)).unwrap();
    // At height h above the base the sloping line is at x=24-h; the wall
    // at depth z is x=sqrt((10-0.1h)^2-z^2). Integrate the positive gap.
    let area=|z:f64| {
        let end=(46.-(46.*46.-4.*0.99*(476.+z*z)).sqrt())/(2.*0.99);
        let primitive=|r:f64| {let x=(r*r-z*z).sqrt();(r*x-z*z*(r+x).ln())/2.};
        24.*end-end*end/2.-(primitive(10.)-primitive(10.-0.1*end))/0.1
    };
    let intervals=1000;
    let dz=3./intervals as f64;
    let integral=(0..=intervals).map(|i|area(i as f64*dz)*
        if i==0||i==intervals {1.} else if i%2==1{4.}else{2.}).sum::<f64>()*2.*dz/3.;
    let expected=38400.+10.*std::f64::consts::PI*(100.+70.+49.)+integral;
    assert!(m.exact && (m.volume-expected).abs()<0.0005,"{} vs {expected}, {:?}",m.volume,m.approximation_reason());
}

fn thin_l(t: f64) -> Solid {
    let corners = [[60., 0.], [60., t], [t, t], [t, 60.], [0., 60.]];
    Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: [0., 0.], segments: corners.into_iter().map(|to| Segment::Line { to }).collect() }] },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    }
}

#[test]
fn a_gusset_over_the_fillet_of_a_thin_sheet_bracket_stays_inside_its_walls() {
    // The blank around the pocket must not reach through a wall thinner than its margin.
    use std::f64::consts::PI;
    for (t, r) in [(2., 3.), (2., 5.), (3., 5.)] {
        let shape = Solid::Fillet { solid: Box::new(thin_l(t)), radius: r, edges: vec![[t, t, 0.]] };
        let filled = r * r * (1. - PI / 4.);
        let expected = 80. * (60. * t + (60. - t) * t + filled) + 6. * (450. - filled);
        let m = MeshEngine::new().build(&rib(shape, &[[t, t + 30.], [t + 30., t]], false)).unwrap();
        assert!(m.exact && (m.volume - expected).abs() < 0.0005, "t={t} r={r}: {} vs {expected}", m.volume);
    }
}

#[test]
fn over_a_fillet_a_short_line_reaches_the_wall_as_over_a_sharp_corner_and_the_open_side_is_refused() {
    use std::f64::consts::PI;
    // A line that stops 2 mm short of the wall is carried on to it, as on a sharp corner.
    let line = [[8., 36.], [36., 6.]];
    let sharp = MeshEngine::new().build(&rib(stock(6., 60.), &line, false)).unwrap();
    let pocket = 30. * (30. + 2. * 30. / 28.) / 2.;
    assert!(sharp.exact && (sharp.volume - (80. * 684. + 6. * pocket)).abs() < 0.0005, "{}", sharp.volume);
    let filled = 25. * (1. - PI / 4.);
    let round = MeshEngine::new().build(&rib(rounded_corner(5.), &line, false)).unwrap();
    let expected = 80. * (684. + filled) + 6. * (pocket - filled);
    assert!(round.exact && (round.volume - expected).abs() < 0.0005, "{} vs {expected}", round.volume);
    let open = MeshEngine::new().build(&rib(rounded_corner(5.), &[[6., 36.], [36., 6.]], true));
    assert!(matches!(open, Err(ref e) if e.to_string().contains("do not enclose a space")), "{:?}", open.map(|m| m.volume));
}

#[test]
fn a_hole_on_the_top_of_the_base_under_an_approximate_rib_takes_the_edge_beside_the_fillet() {
    // The mesh joins the base's end edge, the fillet's arc and the wall's end edge into one
    // display edge. The straight piece beside the fillet still names itself by its point.
    let mut tag=NodeTag::new(1,"Extrude 1");
    tag.curves=(1..=6).map(|n|(n,format!("Line {n}"))).collect();
    let stock=Solid::Fillet{solid:Box::new(stock(6.,60.).tagged(tag)),radius:5.,edges:vec![[6.,6.,0.]]}.tagged(NodeTag::new(2,"Fillet 1"));
    let shape=rib(stock,&[[6.,36.],[20.,25.],[36.,6.]],false).tagged(NodeTag::new(3,"Bent rib"));
    let mesh=MeshEngine::new().build(&shape).unwrap();
    assert!(!mesh.exact);
    let at=FacePick{point:[40.,6.,-10.],normal:[0.,1.,0.]};
    let face=mesh.face_at(at.point,at.normal).unwrap() as usize;
    let (name,grid,plane)=mesh.sketch_support(face).expect("the base's top keeps its exact name");
    let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let projected=mesh.project_edges(&name,frame).unwrap();
    let hole=HolePlacement::new(&mesh,placement_matrix([0.;3],[0.;3]),at,Some(&name)).unwrap();
    let mut edges=Vec::new();
    for p in [[60.,6.,0.],[30.,6.,-40.]] {
        let edge=hole.edge_at(mesh.edge_at(p).unwrap() as usize,p).expect("a straight edge of the base's top");
        assert!(projected.iter().any(|e| e.name.faces==edge.faces));
        edges.push(edge);
    }
    // The arc of the same display edge is not that edge.
    let arc=[6.+5.*(1.-0.5_f64.sqrt()),6.+5.*(1.-0.5_f64.sqrt()),-40.];
    assert!(mesh.edge_at(arc).is_some_and(|i| hole.edge_at(i as usize,arc).is_none()));
    let (picked,_)=hole.from_edges(&[edges.remove(0),edges.remove(0)]).unwrap();
    for i in 0..3 {assert!((picked.point[i]-at.point[i]).abs()<1e-6,"{:?}",picked.point);}
}
