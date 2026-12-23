#[test]
fn traps(){
 let mut f=std::fs::File::create(format!("/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/{}-traps.tsv",tag())).unwrap();
 writeln!(f,"id\troute\tpred\tmiss\tdoubt\tok\tstep\tshown\traw\thand\tdelta\tpred_xyz\tv\tvhand\tdv\tvok\ta\tahand\tda\taok").unwrap();
 for gap in [10.,30.,45.,80.]{
 for tip in [8.,15.,22.]{
 for a in [0.5,1.99997,2.00003,3.]{
 let l=30.;let s=2.-gap*1e-6;
 let p=[[0.,0.],[l,0.],[l,6.],[tip,2.],[0.,6.]];
 let (area,[x,y],per)=poly_area_moment(&p);
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);
 d.sketch_add(sk,Outline::Path{start:p[0],segments:p[1..].iter().chain(&p[..1]).map(|&to|Segment::Line{to}).collect()}).unwrap();
 let ex=d.extrude(sk,20.).unwrap();
 // x=1..3, y=a..4; at x=3 the shallowest far boundary is y=4.5
 let c=[2.,(4.+a)/2.,10.];let bx=boxcut(&mut d,ex,c,[2.,4.-a,22.],[0.;3]);
 let ch=d.chamfer(bx,s,vec![[l/2.,0.,0.]]).unwrap();
 let h=sub(Hand{v:area*20.,a:2.*area+per*20.,c:[x/area,y/area,10.]},l*s*s/2.,[l/2.,s/3.,s/3.],l*s*(SQRT_2-2.)-s*s);
 let w=2.;let b=4.-a;let t=(s-a).max(0.);
 let void=sub(Hand{v:w*b*20.,a:0.,c},w*t*t/2.,[2.,a+t/3.,t/3.],0.);
 let da=2.*(20.*b-t*t/2.)+w*(40.-t)-w*(2.*b+t*(SQRT_2-1.));
 let hand=sub(h,void.v,void.c,da);
 record(&mut f,&format!("gap{gap}_tip{tip}_slot{a}"),d,ch,hand,None);
 }}}
}
