#[test]fn i3_two_nearby_crossings(){
 use solid_model::{LooseCurve,SketchPoint::At};
 for coincident in [false,true]{
 let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
 let horizontal=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([2.,20.]),b:At([30.,20.])}).unwrap();
 let false_target=if coincident{app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([3.,20.]),b:At([25.,20.])}).unwrap()}else{app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([10.,12.]),b:At([10.,29.])}).unwrap()};
 let intended=app.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([10.4,10.]),b:At([10.4,28.])}).unwrap();
 press(&mut cx,&mut app,ids!(sketch_point));let grid=[10.,20.];let pointer=[10.4,20.];let predicted=app.s.doc.sketch_place_on(id,None,pointer,grid,1.,None).unwrap();
 viewport(&mut cx,&mut app,ViewportAction::SketchClick{point:grid,raw:pointer,reach:1.,snap:Snap::Grid,additive:false,double:false});
 let g=app.s.doc.sketch_geometry(id).unwrap();let(p,placed)=g.points.last().unwrap();println!("CROSS collinear={coincident} pointer={pointer:?} grid={grid:?} predicted={:?} actual={placed:?} tied={:?} intended={intended} primary={horizontal} other={false_target} status={}",predicted.at,ties_of(&app,id,*p),status(&cx,&app));
 }}
