from pathlib import Path
import os,subprocess
o=Path(os.environ['O']); p=o/'probes'
def fun(f,sig):
 s=Path(f).read_text();i=s.index(sig);return s[i:s.index('\n}',i)+2]
b=fun('crates/engine/src/extrusion_end/first_wall/band.rs','pub(super) fn along').replace('pub(super) ','')
s=fun('crates/engine/src/repeat.rs','pub(crate) fn is_straight')
d=Path('crates/engine/src/display.rs')
c='type P3=[f64;3];\nmod display {type V=super::P3;\n'+'\n'.join(fun(d,'pub(crate) fn '+f+'(') for f in ['dot','sub'])+'\n}\n'+b+'\n'+s
c+='''
fn main(){
    let t=1e-8;let line=[[0.,0.,0.],[10.,0.,0.]];
    for (name,p,want) in [("end inside slack",[10.+0.8*t,0.,0.],true),("end outside slack",[10.+1.2*t,0.,0.],false),("diagonal corner",[10.+0.8*t,0.8*t,0.],true),("beside",[10.,1.2*t,0.],false)]{
        let v=along(line,[[9.,0.,0.],p],t);println!("{name}: {v}, end distance {}",(p[0]-10.).hypot(p[1]));assert_eq!(v,want);
    }
    for gap in [1e-3,4.*t,0.5*t]{
        let edge1=[[0.,0.,0.],[1.,0.,0.]];let edge2=[[1.+gap,0.,0.],[2.,0.,0.]];
        for chord in [[[0.5,0.,0.],[1.5,0.,0.]],[[1.,0.,0.],[1.+gap,0.,0.]]]{
            println!("gap {gap} chord {chord:?}: {}",[edge1,edge2].into_iter().any(|edge|along(edge,chord,t)));
        }
    }
    for len in [10.,1_000_000.]{
        for bow in [0.0001,0.005,0.02]{
            println!("line kind length {len} mid bow {bow} straight {}",is_straight(&[[0.,0.,0.],[len/2.,bow,0.],[len,0.,0.]]));
        }
    }
}
'''
(p/'trim_predicate.rs').write_text(c)
subprocess.run(['rustc','--edition=2021',p/'trim_predicate.rs','-o',o/'trim_predicate'],check=True)
subprocess.run([o/'trim_predicate'],check=True)
