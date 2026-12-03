#[test]
fn review_i_click_exactly_at_an_off_grid_crossing(){
    use solid_model::{LooseCurve,SketchPoint::At};
    let (mut cx,mut app)=widget_tree_without_a_window();
    press(&mut cx,&mut app,ids!(sketch_front));
    let id=sketch_id(&app);
    let a=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([2.,10.3]),b:At([20.,10.3])}).unwrap();
    let b=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([8.3,2.]),b:At([8.3,20.])}).unwrap();
    press(&mut cx,&mut app,ids!(sketch_line));
    click(&mut cx,&mut app,[4.,6.]);
    viewport(&mut cx,&mut app,ViewportAction::SketchClick{point:[8.,10.],raw:[8.3,10.3],reach:1.,snap:Snap::Grid,additive:false,double:false});
    press(&mut cx,&mut app,ids!(finish_sketch));
    let g=app.s.doc.sketch_geometry(id).unwrap();
    println!("expected curves {a} {b}. points {:?}, relations {:?}",g.points,g.constraints);
    let (p,at)=g.points.iter().min_by(|(_,x),(_,y)| ((x[0]-8.3).hypot(x[1]-10.3)).total_cmp(&((y[0]-8.3).hypot(y[1]-10.3)))).unwrap();
    assert_eq!(ties_of(&app,id,*p).len(),2,"click at actual crossing landed at {at:?}");
}
#[test]
fn review_i_free_click_and_undo_redo(){
    use solid_model::{LooseCurve,SketchPoint::At};
    let (mut cx,mut app)=widget_tree_without_a_window();
    press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let line=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([2.,3.]),b:At([20.,3.])}).unwrap();
    press(&mut cx,&mut app,ids!(sketch_point));
    click(&mut cx,&mut app,[9.,3.]);
    let p=point_at(&app,id,[9.,3.]);assert_eq!(ties_of(&app,id,p),[line]);
    app.command(&mut cx,crate::Command::Undo);
    assert!(app.s.doc.sketch_geometry(id).unwrap().points.into_iter().all(|(x,_)| x!=p));
    app.command(&mut cx,crate::Command::Redo);
    assert_eq!(ties_of(&app,id,p),[line]);
    click_with(&mut cx,&mut app,[12.,3.],Snap::Free);
    let p=point_at(&app,id,[12.,3.]);assert!(ties_of(&app,id,p).is_empty());
    let s=app.s.doc.to_json();assert_eq!(solid_model::Document::from_json(&s).unwrap().to_json(),s);
}
#[test]
fn review_i_drag_fixed_point_to_unrelated_line(){
    use solid_model::{LooseCurve,SketchPoint::At,DrawRelation};
    let (mut cx,mut app)=widget_tree_without_a_window();
    press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let point=app.s.doc.sketch_add_point(id,[10.,4.],&[DrawRelation::Fix(0)]).unwrap();
    let line=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([2.,14.]),b:At([18.,14.])}).unwrap();
    let before=app.s.doc.sketch_geometry(id).unwrap();
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Pick);
    viewport(&mut cx,&mut app,ViewportAction::SketchDragBegin{index:0});
    viewport(&mut cx,&mut app,ViewportAction::SketchDrag{point:[10.,14.],snap:Snap::Grid,reach:1.});
    viewport(&mut cx,&mut app,ViewportAction::SketchDragEnd);
    let after=app.s.doc.sketch_geometry(id).unwrap();
    println!("fixed {point}, target {line}. before {:?}, after {:?}, ties {:?}, status {}",before.points,after.points,ties_of(&app,id,point),status(&cx,&app));
    assert_eq!(before,after,"dragging an immobile point changed the line under the mouse");
}
#[test]
fn review_i_drag_on_then_off(){
    use solid_model::{LooseCurve,SketchPoint::At};
    let (mut cx,mut app)=widget_tree_without_a_window();
    press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let p=app.s.doc.sketch_add_point(id,[9.,4.],&[]).unwrap();
    let l=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([2.,14.]),b:At([18.,14.])}).unwrap();
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Pick);
    for (at,snap) in [([9.,14.],Snap::Grid),([12.,18.],Snap::Free)]{
        viewport(&mut cx,&mut app,ViewportAction::SketchDragBegin{index:0});
        viewport(&mut cx,&mut app,ViewportAction::SketchDrag{point:at,snap,reach:1.});
        viewport(&mut cx,&mut app,ViewportAction::SketchDragEnd);
        assert_eq!(ties_of(&app,id,p),[l]);println!("drag {at:?}: {:?}",app.s.doc.sketch_geometry(id).unwrap().points);
    }
    app.command(&mut cx,crate::Command::Undo);
    app.command(&mut cx,crate::Command::Undo);
    assert!(ties_of(&app,id,p).is_empty());assert_eq!(point_at(&app,id,[9.,4.]),p);
}
#[test]
fn review_i_two_axes_then_sizes(){
    let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Rectangle);
    click(&mut cx,&mut app,[0.,7.]);click(&mut cx,&mut app,[13.,0.]);
    let sk=crate::features::sketch(&app.s.doc,id).unwrap().clone();let mut ids=vec![];
    println!("after rectangle {:?} freedom {:?}",sk.constraints,app.s.doc.sketch_state(id).unwrap().freedom);
    for (a,b,w) in [([0.,7.],[13.,7.],13.),([13.,7.],[13.,0.],7.)]{
        let line=curve_through(&app,id,a,b);ids.push(app.s.doc.sketch_constrain(id,Constraint::Length(line,w)).unwrap());
    }
    println!("dimensions {:?} freedom {}",ids,app.s.doc.sketch_state(id).unwrap().freedom);
    assert_eq!(app.s.doc.sketch_state(id).unwrap().freedom,0);
    let l=point_at(&app,id,[0.,7.]);let r=point_at(&app,id,[13.,0.]);
    assert!(app.s.doc.sketch_constrain(id,Constraint::Distance(l,r,13f64.hypot(7.))).is_err());
}
#[test]
fn review_i_parallel_lines_arent_a_crossing(){
    use solid_model::{LooseCurve,SketchPoint::At};
    for x in [10.,1_000_000.] {
        let (mut cx,mut app)=widget_tree_without_a_window();
        press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
        for y in [10.,10.0008]{
            app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([x-8.,y]),b:At([x+8.,y])}).unwrap();
        }
        press(&mut cx,&mut app,ids!(sketch_point));
        viewport(&mut cx,&mut app,ViewportAction::SketchClick{point:[x,10.],raw:[x,10.],reach:1.,snap:Snap::Grid,additive:false,double:false});
        let g=app.s.doc.sketch_geometry(id).unwrap();let p=crate::features::sketch(&app.s.doc,id).unwrap().free_points()[0].0;
        println!("x={x} points {:?} constraints {:?} status {}",g.points,g.constraints,status(&cx,&app));
        assert_eq!(ties_of(&app,id,p),[1],"two disjoint parallel segments");
    }
}
#[test]
fn review_i_dropped_point_freedom_text(){
    use solid_model::{LooseCurve,SketchPoint::At,DrawRelation};
    let (mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    app.s.doc.sketch_add_point(id,[10.,4.],&[]).unwrap();
    app.s.doc.sketch_add_curve_with(id,LooseCurve::Line{a:At([2.,14.]),b:At([18.,14.])}, &[DrawRelation::Fix(0),DrawRelation::Fix(1)]).unwrap();
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Pick);
    viewport(&mut cx,&mut app,ViewportAction::SketchDragBegin{index:0});
    viewport(&mut cx,&mut app,ViewportAction::SketchDrag{point:[10.,14.],snap:Snap::Grid,reach:1.});
    viewport(&mut cx,&mut app,ViewportAction::SketchDragEnd);
    let actual=app.s.doc.sketch_state(id).unwrap().freedom;
    let said=status(&cx,&app);println!("actual={actual} status={said}");
    assert_eq!(actual,1);assert!(said.contains("1 degree of freedom"),"{said}");
}
#[test]
fn review_i_trim_and_standalone_points(){
    use solid_engine::Segment;
    let (mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let mut edges=vec![];
    for (a,b) in [([1.,7.],[21.,7.]),([8.,2.],[8.,13.]),([14.,2.],[14.,13.])]{
        edges.push(app.s.doc.sketch_add_path(id,a,&[Segment::Line{to:b}],&[]).unwrap()[0]);
    }
    press(&mut cx,&mut app,ids!(sketch_point));let mut ps=vec![];
    for x in [4.,11.,18.]{click(&mut cx,&mut app,[x,7.]);let p=point_at(&app,id,[x,7.]);assert_eq!(ties_of(&app,id,p),[edges[0]]);ps.push(p);}
    let msg=app.s.doc.sketch_trim(id,edges[0],[11.,7.]).unwrap();
    let geo=app.s.doc.sketch_geometry(id).unwrap();
    for p in &ps{
        let curves=ties_of(&app,id,*p); assert_eq!(curves.len(),1);
        let c=geo.curves.iter().find(|(k,_)|*k==curves[0]).unwrap().1;
        let at=geo.points.iter().find(|(k,_)|*k==*p).unwrap().1;
        println!("after trim {msg} point {p} at {at:?}, curve {c:?} distance to actual piece {:?}",crate::dimensions::curve_distance(&geo,c,at));
    }
    assert_ne!(ties_of(&app,id,ps[0]),ties_of(&app,id,ps[2]));
    app.command(&mut cx,crate::Command::Undo);for p in &ps{assert_eq!(ties_of(&app,id,*p),[edges[0]]);}
    let raw=app.s.doc.to_json();let converted=raw.replacen("\"type\": \"line\",","\"type\": \"line\", \"construction\": true,",1);
    let converted=converted.replacen("\"drawing\": true","\"drawing\": false",1);assert_ne!(raw,converted);
    let doc=solid_model::Document::from_json(&converted).unwrap();
    assert!(crate::features::sketch(&doc,id).unwrap().is_construction(edges[0]));
    assert!(doc.sketch_geometry(id).unwrap().constraints.contains(&(1,Constraint::PointOn(ps[0],edges[0]))));
}
#[test]
fn review_i_circle_contact_and_copy_motion(){
    use solid_model::{LooseCurve,SketchPoint::At,DrawRelation,SketchPatternMember as M,SketchPatternLayout as L,SketchRowDirection as D};
    for kind in ["mirror","row","ring"]{
        let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
        let arc=app.s.doc.sketch_add_curve(id,LooseCurve::Circle{center:At([10.,10.]),radius:5.}).unwrap();
        let axis=app.s.doc.sketch_add_curve_with(id,LooseCurve::Line{a:At([1.,-20.]),b:At([1.,30.])},&[DrawRelation::Fix(0),DrawRelation::Fix(1)]).unwrap();
        let pivot=app.s.doc.sketch_datum(id,solid_model::SketchDatum::Origin).unwrap();
        press(&mut cx,&mut app,ids!(sketch_point));let words=hover(&mut cx,&mut app,[13.,14.]);click(&mut cx,&mut app,[13.,14.]);
        let p=point_at(&app,id,[13.,14.]);assert_eq!(ties_of(&app,id,p),[arc]);let seed=[M::Point(p)];assert!(words.to_lowercase().contains("circle"));
        let doc=&mut app.s.doc;
        let copies=match kind{"mirror"=>doc.sketch_mirror_members(id,&seed,axis),
            "row"=>doc.create_sketch_pattern_members(id,&seed,L::Row{direction:D::X,count:[3,1],spacing:[7.,9.]}),
            _=>doc.create_sketch_pattern_members(id,&seed,L::Ring{count:4,pivot})}.unwrap();
        for change in [false,true]{
            if change{doc.sketch_move_point(id,p,[14.,13.]).unwrap();}
            let g=doc.sketch_geometry(id).unwrap();let pos=|k|g.points.iter().find(|(i,_)|*i==k).unwrap().1;
            let [x,y]=pos(p);let wanted=match kind{"mirror"=>vec![[2.-x,y]],"row"=>vec![[x+7.,y],[x+14.,y]],_=>vec![[-y,x],[-x,-y],[y,-x]]};
            let actual:Vec<_>=copies.iter().map(|m|match *m{M::Point(i)=>pos(i),_=>panic!()}).collect();
            println!("circle {kind} moved {change} seed {:?} copies {actual:?} want {wanted:?}",[x,y]);
            assert_eq!(wanted.len(),actual.len());for w in wanted{assert!(actual.iter().any(|q|(w[0]-q[0]).hypot(w[1]-q[1])<1e-5));}
        }
    }
}
#[test]
fn review_i_arc_hover_promises_a_relation_and_point_stays_on_arc(){
    use solid_model::{LooseCurve,SketchPoint::At};
    let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let arc=app.s.doc.sketch_add_curve(id,LooseCurve::Arc{center:At([10.,10.]),start:At([15.,10.]),end:At([10.,15.]),clockwise:false}).unwrap();
    press(&mut cx,&mut app,ids!(sketch_point));let said=hover(&mut cx,&mut app,[13.,14.]);click(&mut cx,&mut app,[13.,14.]);let p=point_at(&app,id,[13.,14.]);
    let g=app.s.doc.sketch_geometry(id).unwrap();let status=status(&cx,&app);println!("arc before {said}; after {status}; relations {:?}",g.constraints);
    assert!(said.contains("Arc"));app.s.doc.sketch_move_point(id,p,[19.,19.]).unwrap();let g=app.s.doc.sketch_geometry(id).unwrap();
    let distance=crate::dimensions::curve_distance(&g,g.curves.iter().find(|(k,_)|*k==arc).unwrap().1,*g.points.iter().find(|(k,_)|*k==p).map(|(_,xy)|xy).unwrap()).unwrap();
    println!("distance off arc after drag {distance}");assert!(distance<1e-6);
}
#[test]
fn review_i_typed_two_segments_with_first_point_on_support(){
    use solid_model::{LooseCurve,SketchPoint::At};
    let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
    let line=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([3.,6.]),b:At([20.,6.])}).unwrap();
    press(&mut cx,&mut app,ids!(sketch_line));click(&mut cx,&mut app,[10.,6.]);
    for entry in ["12 90","7 0"]{
        let effect=app.s.editor.as_mut().unwrap().drawing.typed(entry);
        app.drawing_effect(&mut cx,effect);
    }
    assert!(app.sketch_key(&mut cx,KeyCode::Escape,false));let p=point_at(&app,id,[10.,6.]);assert_eq!(ties_of(&app,id,p),[line]);
    let g=app.s.doc.sketch_geometry(id).unwrap();println!("typed tied chain {:?}",g.constraints);
    for n in [7.,12.]{assert!(g.constraints.iter().any(|(_,c)|matches!(c,Constraint::Length(_,v) if *v==n)));}
    let saved=app.s.doc.items().to_vec();app.command(&mut cx,crate::Command::Undo);app.command(&mut cx,crate::Command::Redo);assert_eq!(app.s.doc.items(),&saved);
}
