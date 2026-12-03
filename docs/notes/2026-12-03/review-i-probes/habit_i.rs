#[test]
fn review_i_branch_through_three_edits_in_new_existing_and_extruded_sketch(){
    for (new,extrude) in [(false,false),(true,false),(true,true),(false,true)]{
        let(mut cx,mut app)=widget_tree_without_a_window();
        let c=|app:&mut App,cx:&mut Cx,s|{assert!(app.command(cx,Command::Sketch(s)));};
        let id=if new{
            c(&mut app,&mut cx,SketchCommand::New(Plane::Xy));app.s.editor.as_ref().unwrap().id
        }else{
            let i=app.s.doc.add_sketch(Plane::Xy);
            app.s.doc.sketch_add(i,Outline::Rect{center:[2.,2.],size:[4.,4.]}).unwrap();
            app.s.selection=vec![i];c(&mut app,&mut cx,SketchCommand::Edit);i
        };
        if new&&extrude{app.s.doc.sketch_add(id,Outline::Rect{center:[2.,2.],size:[4.,4.]}).unwrap();}
        c(&mut app,&mut cx,SketchCommand::Tool(SketchTool::Point));
        for p in [[22.,13.],[28.,14.],[38.,16.]]{click(&mut cx,&mut app,p);}
        assert_eq!(points(&app,id),3);
        for i in (0..3).rev(){app.command(&mut cx,Command::Undo);assert_eq!(points(&app,id),i);}
        if !(new&&extrude){
            app.command(&mut cx,Command::Undo);assert_eq!(points(&app,id),0);
            assert!(app.s.editor.is_some());assert!(status(&cx,&app).contains("as it was opened"));
        }
        app.command(&mut cx,Command::Redo);assert_eq!(points(&app,id),1);
        click(&mut cx,&mut app,[25.,27.]);assert_eq!(points(&app,id),2);
        assert!(!app.s.doc.can_redo());
        c(&mut app,&mut cx,if extrude{SketchCommand::Feature(crate::features::Feature::Extrude)}else{SketchCommand::Finish});
        assert!(app.s.editor.is_none(),"{}",status(&cx,&app));
        let expected=app.s.doc.items().to_vec();
        let mut n=0;
        while app.s.doc.can_undo(){app.command(&mut cx,Command::Undo);n+=1;assert!(n<32);}
        assert!(app.s.doc.items().is_empty());for _ in 0..n{app.command(&mut cx,Command::Redo);}
        assert_eq!(app.s.doc.items(),expected);
        println!("new {new} extrude {extrude} {n} steps through empty document and back");
    }
}
#[test]
fn review_i_redo_cannot_enter_another_sketch(){
    let(mut cx,mut app)=widget_tree_without_a_window();
    let a=app.s.doc.add_sketch(Plane::Xy);let b=app.s.doc.add_sketch(Plane::Xz);
    for i in [a,b]{app.s.doc.sketch_add(i,Outline::Rect{center:[10.,10.],size:[4.,4.]}).unwrap();}
    app.s.selection=vec![a];app.command(&mut cx,Command::Sketch(SketchCommand::Edit));
    app.command(&mut cx,Command::Sketch(SketchCommand::Tool(SketchTool::Point)));click(&mut cx,&mut app,[4.,7.]);
    app.command(&mut cx,Command::Sketch(SketchCommand::Finish));app.command(&mut cx,Command::Undo);
    app.s.selection=vec![b];app.command(&mut cx,Command::Sketch(SketchCommand::Edit));
    app.command(&mut cx,Command::Redo);assert_eq!(points(&app,a),0);assert_eq!(points(&app,b),0);
    app.command(&mut cx,Command::Sketch(SketchCommand::Finish));app.command(&mut cx,Command::Redo);assert_eq!(points(&app,a),1);
}
#[test]
fn review_i_construction_hole_and_fix(){
    use crate::dimensions::{Command as Rel,Pick};
    let(mut cx,mut app)=widget_tree_without_a_window();let stock=app.s.doc.add(ShapeKind::Box);
    let mesh=MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();app.s.accept_body(stock,Ok(mesh));
    app.command(&mut cx,Command::Sketch(SketchCommand::New(Plane::Xz)));let id=app.s.editor.as_ref().unwrap().id;
    let l=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([-8.,3.]),b:At([8.,3.])}).unwrap();
    app.command(&mut cx,Command::Finish(Finish::Hole));assert!(app.s.editor.is_some());assert!(status(&cx,&app).contains("no point"));
    app.command(&mut cx,Command::Sketch(SketchCommand::Tool(SketchTool::Point)));click(&mut cx,&mut app,[4.,3.]);
    let p=app.s.doc.sketch_hole_points(id)[0].0;assert!(app.s.doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_,c)|*c==Constraint::PointOn(p,l)));
    app.command(&mut cx,Command::Sketch(SketchCommand::Constrain(Rel::Fix)));
    let pick=|app:&mut App,cx:&mut Cx|{let msg=app.s.select_sketch(Some(Pick::Point(p)),false);app.complete_sketch_pick(cx,msg,true);};
    pick(&mut app,&mut cx);let before=app.s.doc.sketch_geometry(id).unwrap();assert!(before.constraints.iter().any(|(_,c)|*c==Constraint::Fix(p)));
    pick(&mut app,&mut cx);assert_eq!(app.s.doc.sketch_geometry(id).unwrap(),before);
    app.command(&mut cx,Command::Finish(Finish::Hole));
    assert!(app.s.editor.is_none(),"{}",status(&cx,&app));let hole=app.s.selection[0];assert_eq!(app.s.doc.hole_sketch(hole),Some(id));
}
#[test]
fn review_i_extrude_after_four_undo_in_a_brand_new_sketch(){
    let(mut cx,mut app)=widget_tree_without_a_window();let c=|a:&mut App,cx:&mut Cx,s|{a.command(cx,Command::Sketch(s));};
    c(&mut app,&mut cx,SketchCommand::New(Plane::Xy));let id=app.s.editor.as_ref().unwrap().id;
    c(&mut app,&mut cx,SketchCommand::Tool(SketchTool::Rectangle));click(&mut cx,&mut app,[2.,3.]);click(&mut cx,&mut app,[14.,11.]);
    c(&mut app,&mut cx,SketchCommand::Tool(SketchTool::Point));click(&mut cx,&mut app,[33.,12.]);click(&mut cx,&mut app,[27.,31.]);
    for _ in 0..4{app.command(&mut cx,Command::Undo);}
    assert_eq!(app.s.editor.as_ref().unwrap().id,id);assert!(app.s.doc.sketch_geometry(id).unwrap().points.is_empty());
    app.command(&mut cx,Command::Redo);assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(),1);click(&mut cx,&mut app,[31.,15.]);assert_eq!(points(&app,id),1);assert!(!app.s.doc.can_redo());
    c(&mut app,&mut cx,SketchCommand::Feature(crate::features::Feature::Extrude));assert!(app.s.editor.is_none());let expected=app.s.doc.items().to_vec();
    let mut n=0;while app.s.doc.can_undo(){app.command(&mut cx,Command::Undo);n+=1;assert!(n<20);}
    for _ in 0..n{app.command(&mut cx,Command::Redo);}assert_eq!(app.s.doc.items(),expected);
}
#[test]
fn review_i_fix_pressed_before_pick_on_fixed_support_and_crossing(){
    use crate::dimensions::{Command as Rel,Pick};
    use solid_model::DrawRelation;
    for crossing in [false,true]{
        let(mut cx,mut app)=widget_tree_without_a_window();app.command(&mut cx,Command::Sketch(SketchCommand::New(Plane::Xy)));let id=app.s.editor.as_ref().unwrap().id;
        for (a,b) in [([2.,8.],[18.,8.]),([9.,2.],[9.,18.])].into_iter().take(if crossing{2}else{1}){
            app.s.doc.sketch_add_curve_with(id,LooseCurve::Line{a:At(a),b:At(b)},&[DrawRelation::Fix(0),DrawRelation::Fix(1)]).unwrap();
        }
        app.command(&mut cx,Command::Sketch(SketchCommand::Tool(SketchTool::Point)));click(&mut cx,&mut app,[9.,8.]);
        let p=app.s.doc.sketch_hole_points(id)[0].0;let before=app.s.doc.sketch_state(id).unwrap().freedom;
        app.command(&mut cx,Command::Sketch(SketchCommand::Constrain(Rel::Fix)));let msg=app.s.select_sketch(Some(Pick::Point(p)),false);app.complete_sketch_pick(&mut cx,msg,true);
        let g=app.s.doc.sketch_geometry(id).unwrap();let fixed=g.constraints.iter().any(|(_,c)|*c==Constraint::Fix(p));
        let actual=app.s.doc.sketch_state(id).unwrap().freedom;
        println!("fix after support crossing {crossing} was {before} now {actual} added Fix {fixed} says {}",status(&cx,&app));
        assert_eq!(actual,0);assert_eq!(fixed,!crossing);
    }
}
#[test]
fn review_i_undo_limit_cannot_claim_the_sketch_is_as_opened(){
    let(mut cx,mut app)=widget_tree_without_a_window();app.command(&mut cx,Command::Sketch(SketchCommand::New(Plane::Xy)));let id=app.s.editor.as_ref().unwrap().id;
    let p=app.s.doc.sketch_add_point(id,[1.,3.],&[]).unwrap();
    for i in 0..200{app.s.doc.sketch_move_point(id,p,[2.+i as f64,3.]).unwrap();}
    for _ in 0..200{app.command(&mut cx,Command::Undo);}
    assert!(app.s.editor.is_some());assert_eq!(points(&app,id),1);
    app.command(&mut cx,Command::Undo);
    let message=status(&cx,&app);println!("oldest retained step left {} point; status {message}",points(&app,id));
    assert!(!message.contains("as it was opened"));
}
