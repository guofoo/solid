#[test]fn scan(){
for k in [1.,0.001,1000.]{
for gap in [1e-3,1e-4,5e-5,2e-5,1e-5,5e-6,2e-6,1e-6,1e-7,1e-8,1e-9]{
for off in [0.,10000.,1e6,1e7,5e7,9e7]{
for r in [3.,17.,37.,45.,83.]{
let s=boolean(bx([100.*k,20.*k,100.*k]),BoolMode::Difference,place(bx([20.*k,40.*k,30.*k]),[40.*k-gap,0.,0.],[0.;3]));
let mm=mesh(&place(s,[off,0.,0.],[r,r,0.]));
let msg=match mm{Ok(m)=>figures(&m,0.),Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{k}-{gap}-{off}-{r}\t10/0/24\t{msg}");
}}}}}
