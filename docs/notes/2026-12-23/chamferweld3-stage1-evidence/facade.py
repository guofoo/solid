from pathlib import Path
import os,shutil,difflib
d=Path(os.environ["D"])
src=Path("vendor/csg_brep_model")
target=d/'facade'
shutil.copytree(src,target,dirs_exist_ok=True)
p=target/'Cargo.toml'
p.write_text(p.read_text().replace('../../../mp/',str((Path.cwd()/'../mp').resolve())+'/').replace('../csg_brep"',str(Path('vendor/csg_brep').resolve())+'"'))
s=(src/'src/engine.rs').read_text()
def save(name,t,path="src/engine.rs",old=s):
 (d/(name+'.diff')).write_text(''.join(difflib.unified_diff(old.splitlines(True),t.splitlines(True),'a/'+path,'b/'+path)))
save('ordinary',s.replace('b.chamfered || b.chamfer_weld.distance > 0.','b.chamfer_weld.distance > 0.'))
t=s.replace('fn entities_of(',(d/'after.rs').read_text()+'\nfn entities_of(')
t=t.replace('            let mut chamfered = matches!', '''            let carry = if self.chamfer_weld.distance == 0. {
                let input = step.inputs.first().and_then(|key| self.bodies.get(key));
                match (&step.op, input) {
                    (BrepOp::Chamfer{..},Some(stock)) => after_weld(&self.kernel,stock,&step.op,None),
                    (BrepOp::Boolean{mode:BoolMode::Difference},Some(stock)) if step.inputs.len()==2 => {
                        let mut key = step.inputs[1];
                        let mut plain = false;
                        for _ in 0..steps.len() {
                            let Some(node)=steps.iter().find(|node|node.key==key) else {break};
                            match node.op {
                                BrepOp::Box{..}=>{plain=true;break;}
                                BrepOp::Place{..} if node.inputs.len()==1 => key=node.inputs[0],
                                _=>break,
                            }
                        }
                        if plain { after_weld(&self.kernel,stock,&step.op,self.bodies.get(&step.inputs[1])) } else {None}
                    }
                    _=>None,
                }
            } else {None};
            let mut chamfered = matches!''').replace('            if self.separated_union(step) {','''            if let Some(reference) = carry {
                self.chamfer_weld.local = Some(reference);
            } else if self.separated_union(step) {''')
save('C',t)
eng=Path("crates/engine/Cargo.toml")
save('private',eng.read_text().replace('../../vendor/csg_brep_model',str(target)),str(eng),eng.read_text())
