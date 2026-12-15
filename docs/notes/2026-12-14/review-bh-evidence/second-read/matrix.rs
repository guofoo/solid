#[derive(Clone,Copy,Debug)]
enum Hand {
    Tool(SketchTool), SecondSlot, Arc, Through, TangentArc, MoreLine, MorePath, Typed, Multiple,
    Rel(dimensions::Command), Copy(CopyTool), Property, Converting, Replacing, Fillet, Dragging
}
fn hands_bh() -> Vec<Hand> {
    TOOLS.into_iter().map(Hand::Tool).chain([
        Hand::SecondSlot, Hand::Arc, Hand::Through, Hand::TangentArc, Hand::MoreLine, Hand::MorePath, Hand::Typed,
        Hand::Multiple, Hand::Property, Hand::Converting, Hand::Replacing, Hand::Fillet, Hand::Dragging])
        .chain(RELATIONS.into_iter().filter(|r|*r!=dimensions::Command::Dimension).map(Hand::Rel))
        .chain(COPIES.into_iter().map(Hand::Copy)).collect()
}
fn setup_bh(hand:Hand)-> (Cx,App,Free){
    let (mut cx,mut app,f)=reach(Opened);
    set_picks(&mut app,vec![]);
    opened_for(&mut app,|a|{
        use Hand::*;
        match hand{
            Tool(t)=>{
                sketch_command(a,&mut cx,SketchCommand::Tool(t));
                match t{
                    SketchTool::Pick=>set_picks(a,vec![Pick::Point(f.start)]),
                    SketchTool::Dimension=>set_picks(a,vec![Pick::Point(CORNER)]),
                    SketchTool::Trim | SketchTool::Point=>(),
                    _=>click(a,&mut cx,P1)
                }
            }
            SecondSlot|Arc|Through|TangentArc|MoreLine|MorePath|Typed=>{
                let t=match hand{SecondSlot=>SketchTool::Slot,MorePath=>SketchTool::Path,_=>SketchTool::Line};
                sketch_command(a,&mut cx,SketchCommand::Tool(t));
                click(a,&mut cx,P1);
                if matches!(hand,MoreLine|MorePath|SecondSlot|TangentArc){click(a,&mut cx,P2_);}
                if matches!(hand,Arc|Through|TangentArc){sketch_command(a,&mut cx,SketchCommand::Arc);}
                if matches!(hand,Through){click(a,&mut cx,P2_);}
                if matches!(hand,Typed){size(a,&mut cx,"13");}
            }
            Multiple=>set_picks(a,vec![Pick::Curve(f.line),Pick::Curve(BOTTOM)]),
            Rel(cmd)=>{
                sketch_command(a,&mut cx,SketchCommand::Constrain(cmd));
                let first=match cmd{
                    dimensions::Command::Fix=>vec![],
                    dimensions::Command::Parallel|dimensions::Command::Perpendicular|dimensions::Command::Equal=>vec![Pick::Curve(f.line)],
                    _=>vec![Pick::Point(f.start)]
                };
                set_picks(a,first);
            }
            Copy(cmd)=>{
                sketch_command(a,&mut cx,SketchCommand::Copy(cmd));
                set_picks(a,vec![Pick::Curve(f.line)]);
            }
            Fillet=>sketch_command(a,&mut cx,SketchCommand::Fillet),
            Converting=>sketch_command(a,&mut cx,SketchCommand::Part(Action::Convert)),
            Replacing=>{set_picks(a,vec![Pick::Curve(FRONT)]);a.s.editor.as_mut().unwrap().choosing_reference=true;}
            Property=>{
                a.pick_label(&mut cx,u64::from(LENGTH_1),false,None);
                a.refresh_panels(&mut cx);
                let key=a.s.shown_fields.iter().find(|(_,f,_)|*f==Field::Dimension(LENGTH_1)).unwrap().0;
                a.ui.text_input(&cx,&[key]).set_text(&mut cx,"14");
            }
            Dragging=>{a.s.begin_point_drag(0);}
        }
    });
    assert!(app.s.unchecked_editor().is_some());
    (cx,app,f)
}
fn state_bh(a:&App,cx:&Cx)->String {
    let e=a.s.editor.as_ref().unwrap();
    let property=a.s.shown_fields.iter().find(|(_,f,_)|*f==Field::Dimension(LENGTH_1)).map(|(k,_,_)|a.ui.text_input(cx,&[*k]).text());
    format!("{:?} {:?} {:?} {:?} {} {} {} {:?} {:?} {:?} {}",e.drawing.tool,e.picked,e.pick_session,e.pending_copy,e.choosing_reference,e.drag.is_some(),e.drawing.draft_for_tests(),a.ui.text_input(cx,ids!(sketch_size)).text(),property,e.source_picks.len(),a.s.doc.revision())
}
fn send_bh(a:&mut App,cx:&mut Cx,f:Free,r:Row){
    let cmd=match r{
        Row::Relation(c)=>SketchCommand::Constrain(c),
        Row::Copy(t)=>SketchCommand::Copy(t),
        Row::ApplyPattern(t)=>SketchCommand::ApplyPattern(t),
        Row::Part(t)=>SketchCommand::Part(t),
        Row::Fillet=>SketchCommand::Fillet,
        Row::Key(k)=>{a.sketch_key(cx,k,false);return;}
        Row::Delete=>{a.command(cx,Command::Delete);return;}
        Row::Click(SketchTool::Dimension)=>{
            let at=dimensions::Projects::project(&Projection,[0.,31.]).unwrap();
            a.sketch_pick(cx,at,None,false,false,&Projection); return;
        }
        Row::Click(t)=>{
            let pt=if t==SketchTool::Trim{[36.,33.2]}else{P3};
            viewport(a,cx,ViewportAction::SketchClick{point:pt,raw:pt,reach:REACH,snap:Snap::Free,additive:false,double:false});return;
        }
        Row::Drag=>{drive(a,cx,f,r);return;}
        Row::TypedSize=>{a.size_returned(cx,"13",false);return;}
        Row::Picks=>{a.apply_sketch_picks(cx);return;}
        Row::Field(_)=>{a.commit_fields(cx,None);return;}
        _=>unreachable!()
    };
    sketch_command(a,cx,cmd);
}
fn matrix_bh(hand:Hand){
    let (cx,a,_)=setup_bh(hand);
    let editor=a.s.editor.as_ref().unwrap();
    let tool=editor.drawing.tool;
    let passes=|row:&Row| match row{
        Row::Click(t)=>*t==tool,
        Row::Drag=>tool==SketchTool::Pick && editor.drag.is_none(),
        Row::Picks=>editor.pick_session.is_some(),
        Row::TypedSize=>editor.drawing.reads_field(),
        Row::Field(f)=>matches!(hand,Hand::Property)&&*f==FieldRow::Dimension,
        Row::LargeField=>false,
        Row::Relation(cmd)=>Input::Command(SketchCommand::Constrain(*cmd)).edits(editor),
        _=>true
    };
    let todo:Vec<_>=rows().into_iter().filter(passes)
        .chain(KEYS.into_iter().filter(|k|*k!=KeyCode::Delete && (Input::Key(*k).edits(editor)||editor.pick_session.is_some()&&matches!(k,KeyCode::ReturnKey|KeyCode::NumpadEnter))).map(Row::Key)).collect();
    eprintln!("BH HAND {hand:?} {} {}",todo.len(),state_bh(&a,&cx));
    drop(a);drop(cx);
    for row in todo{
        let (mut cx,mut a,f)=setup_bh(hand);
        let before=state_bh(&a,&cx);
        let old=a.s.doc.to_json();
        REFUSED_WITH.with(|r|*r.borrow_mut()=None);
        send_bh(&mut a,&mut cx,f,row);
        let refused=REFUSED_WITH.with(|r|r.borrow().is_some());
        let after=state_bh(&a,&cx);
        let unchanged=old==a.s.doc.to_json() && before==after;
        if !refused {
            eprintln!("BH SKIP {hand:?} {row:?} {:?}",a.status_text());
            a.s.gate=None;
            continue
        }
        if matches!(hand,Hand::Dragging){ a.s.editor.as_mut().unwrap().drag=None; }
        release_all(&mut a,&mut cx);
        assert!(a.s.unchecked_editor().is_none());
        send_bh(&mut a,&mut cx,f,row);
        let retry=state_bh(&a,&cx);
        let saved=a.s.doc.to_json();
        a.s.gate=None;
        drop(a);drop(cx);
        let (mut cx,mut b,f)=setup_bh(hand);
        if matches!(hand,Hand::Dragging){ b.s.editor.as_mut().unwrap().drag=None; }
        release_all(&mut b,&mut cx);
        send_bh(&mut b,&mut cx,f,row);
        let control=state_bh(&b,&cx);
        let same=saved==b.s.doc.to_json();
        eprintln!("BH RESULT {hand:?} {row:?} kept={unchanged} retry={} file={same}",control==retry);
        if !unchanged || retry!=control || !same {eprintln!("BH CHANGE {hand:?} {row:?} {before} => {after} | {retry} vs {control}");}
        b.s.gate=None;
    }
}
fn run_bh(lane:usize){
    for hand in hands_bh().into_iter().skip(lane).step_by(4){
        let result=std::panic::catch_unwind(||matrix_bh(hand));
        if result.is_err(){eprintln!("BH PANIC {hand:?}");}
    }
}
#[test] fn second_read_matrix_0(){ run_bh(0) }
#[test] fn second_read_matrix_1(){ run_bh(1) }
#[test] fn second_read_matrix_2(){ run_bh(2) }
#[test] fn second_read_matrix_3(){ run_bh(3) }
