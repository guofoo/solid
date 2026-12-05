from pathlib import Path
o=Path(__file__).resolve().parents[1]
base=o/'branch/crates/model/tests'
p=(base/'trim_meetings/trim_table.rs').read_text()
p=p[:p.index('#[test]\nfn trim_cuts_wherever')]
p=p.replace('fn build(clicked: Kind, sides: [Meeting; 2], cutter: Kind)', 'fn build(clicked: Kind, sides: [Meeting; 2], kinds: [Kind; 2])').replace('let cut = match (side, cutter)', 'let cut = match (side, kinds[i])')
p=p.replace('fn check(clicked: Kind, sides: [Meeting; 2], cutter: Kind)', 'fn check(clicked: Kind, sides: [Meeting; 2], cutter: [Kind;2])')
p=p.replace('let tangents_before = tangents(&d, s);','let initial = geometry(&d,s);\n    let tangents_before = tangents(&d, s);')
p=p.replace('!pieces.iter().any(|p| p.0 == k) && c.ends().is_some_and', '''!pieces.iter().any(|p| p.0 == k) && {
                let original=initial.curves.iter().find(|q|q.0==cutter).unwrap().1;
                let get=|p|initial.points.iter().find(|q|q.0==p).unwrap().1;
                match (original,c){
                    (Curve::Line{a,b},Curve::Line{a:u,b:v})=>{
                        let (p0,p1)=(get(a),get(b));
                        let residual=|p:P2|((p1[0]-p0[0])*(p[1]-p0[1])-(p1[1]-p0[1])*(p[0]-p0[0])).abs()/dist(p0,p1);
                        residual(xy(&d,s,u))<1e-6 && residual(xy(&d,s,v))<1e-6
                    }
                    (Curve::Arc{center:a,..}|Curve::Circle{center:a,..},Curve::Arc{center:b,..}|Curve::Circle{center:b,..})=>a==b,
                    _=>false
                }
            } && c.ends().is_some_and''')
p+='''#[test]fn distinct_active_cutter_kinds(){
 let mut total=0;let mut errors=vec![];
 for clicked in KINDS {for left in MEETINGS {for right in MEETINGS {for a in KINDS {for b in KINDS{
   if a==b || left==Meeting::OwnEnd || right==Meeting::OwnEnd || impossible(clicked,[left,left],a).is_some() || impossible(clicked,[right,right],b).is_some(){continue;}
   total+=1;
   let r=std::panic::catch_unwind(||check(clicked,[left,right],[a,b])).unwrap_or_else(|_|Err("cell panicked".into()));
   if let Err(e)=r {errors.push(format!("{clicked:?} {left:?} by {a:?} / {right:?} by {b:?}: {e}"));}
 }}}}}
 eprintln!("mixed cutter cells {total}, failures {}",errors.len());
 assert!(errors.is_empty(),"{}",errors.join("\\n"));
}
'''
parent=(base/'trim_meetings.rs').read_text().replace('trim_meetings/trim_table.rs','review_mixed/table.rs')
(base/'review_mixed').mkdir(exist_ok=True)
(base/'review_mixed/table.rs').write_text(p)
(base/'review_mixed.rs').write_text(parent)
(o/'probes/mixed_generated_table.rs').write_text(p)
(o/'probes/mixed_generated_driver.rs').write_text(parent)

