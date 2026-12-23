fn prism(deg:f64,join:bool)->(Solid,f64,[f64;5]){
let t=deg.to_radians().tan();let x=80.-40.*t;
let mut d=Document::new();
let b=if !join{bent(&mut d,140.,deg,1.)}else{
let lower=poly(&mut d,140.,&[[-80.,0.],[80.,0.],[x,40.],[-80.,40.]]);
let upper=poly(&mut d,140.,&[[-80.,40.],[x,40.],[x,62.],[-80.,62.]]);
d.combine(CombineMode::Union,&[lower,upper]).unwrap()};
let rect=(x+80.)*62.;let tri=(80.-x)*20.;let a=rect+tri;
let hand=[a*140.,2.*a+140.*(160.+40.*t.hypot(1.)+22.+(x+80.)+62.),(rect*(x-80.)/2.+tri*(x+(80.-x)/3.))/a,0.,(rect*31.+tri*40./3.)/a];
(d.tagged_solid_of(b).unwrap(),x,hand)
}
#[test]fn band(){
for deg in [0.01,0.04,0.05,0.06,0.1,1.,29.9,30.,30.1]{
for join in [false,true]{
let(s,x,h)=prism(deg,join);
for route in ["mesh","exact"]{
let m=if route=="mesh"{mesh(&s)}else{exact(&s)};
let msg=match m{Ok(m)=>format!("{}\t{}",m.edge_at([x,0.,40.]).is_some(),figures(&m,0.)),Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{deg}-{join}-{route}\t{h:?}\t{msg}");
}}}}
