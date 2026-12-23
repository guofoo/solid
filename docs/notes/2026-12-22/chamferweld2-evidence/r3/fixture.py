from routes import *
from pathlib import Path
d=Path('crates/model/tests/chamfer_weld')
p=d/'prisms.rs'
s=p.read_text().replace(' for st in my_stocks(){',''' for st in my_stocks(){
 if st.name=="size_2000mm"{
 for mirror in [true,false]{
 let mut d=Document::new();
 let s=st.width()-1e-5;
 let ch=st.build(&mut d,s);
 let mut f=st.hand(s);
 f.v*=6.;
 f.a*=6.;
 let (id,pattern,label)=if mirror{
 let mid=d.mirror_with_mode(ch,Plane3::Xz,-2000.,true,true).unwrap();
 f.c[1]=6000.;
 (mid,PatternKind::Linear{axis:Axis::Y,spacing:8000.,count:3},"pattern_mirror")
 }else{
 f.c=[-4000.,0.,f.c[2]];
 (ch,PatternKind::Circular{axis:Axis::Z,center:[-4000.,0.,0.],angle:360.,count:6},"circular")
 };
 let pid=d.pattern(id,pattern).unwrap();
 d.set_whole_body(pid,true);
 table.row(format!("{label} -0.00001"),d,pid,f);
 }
 }''')
p.write_text(s)
p=d/'contact.rs'
s=p.read_text()
s=s.replace(' rows:usize,',' rows:usize,\n routes:std::collections::BTreeMap<String,Vec<(i64,char)>>,')
s=s.replace(' let m=match built(&solid){Ok(m)=>m,Err(e)=>{','''let answer=built(&solid);
 let route=match &answer{Ok(m) if m.exact=>'E',Ok(_)=>'A',Err(_)=>'F'};
 let (label,gap)=name.rsplit_once(' ').unwrap();
 let nm=(gap.parse::<f64>().unwrap()*1e6).round() as i64;
 let family=format!("{}{label}",self.group);
 if pass=="built" {self.routes.entry(family.clone()).or_default().push((nm,route));}
 else {assert_eq!(self.routes[&family].last(),Some(&(nm,route)),"{key}");}
 let m=match answer{Ok(m)=>m,Err(e)=>{''')
s=s.replace(' let route=if m.exact','''// Check the price separately from coverage. All of these were
 // previously written one or more decimal places coarser.
 let limit=match (family.as_str(),nm){
 ("size_2000mm",-50)|("pattern_mirror"|"circular",-10)=>100.,
 ("scalelong",-50)=>0.1,
 ("scalehuge",45)=>1000.,
 _=>f64::INFINITY
 };
 if step>limit {self.red.push(format!("{key} volume step {step} exceeds {limit}"));}
 let route=if m.exact''')
s=s.replace('rows:0','rows:0,routes:Default::default()')
s=s.replace(' assert!(t.red.is_empty()', '''// Compare the entire route table, so a refusal cannot pass
 // for a covered figure. Within a family read in increasing Size.
 let mut routes=String::new();
 for (label,mut rows) in t.routes {
 rows.sort_unstable();
 let marks:String=rows.iter().map(|r|r.1).collect();
 routes.push_str(&format!("{label} {marks}\\n"));
 }
 assert_eq!(routes,include_str!("routes.txt"));
 assert_eq!(t.rows,1942);
 assert!(t.red.is_empty()''')
p.write_text(s)
groups['pattern_mirror']=[(-10,'e')]
groups['circular']=[(-10,'e')]
(d/'routes.txt').write_text(''.join(n+' '+''.join(r[1].upper() for r in sorted(rows))+'\n' for n,rows in sorted(groups.items())))
