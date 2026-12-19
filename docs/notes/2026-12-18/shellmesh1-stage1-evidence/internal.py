from pathlib import Path
import os,shutil
p=Path(os.environ['P'])
d=p/'internal'
shutil.copytree(Path(os.environ['M'])/'csg_boolean/src',d,dirs_exist_ok=True)
f=d/'boolean.rs';s=f.read_text()
far=s[s.index('    for (index, operand) in [a, b].into_iter().enumerate() {',s.index('let near = result.triangles.len();')):s.index('    remove_flat_triangles(&mut result, near);')]
s=s.replace('    // Join numerically', '''    macro_rules! dump { ($name:expr)=>{{
    let mut result=result.clone();
'''+far+'''
    crate::emit($name,&result);
    }};}
    crate::emit("refA",&coref.mesh_a);
    crate::emit("refB",&coref.mesh_b);
    dump!("join");
    // Join numerically''')
for before,name in [('report.weld_refused = weld_refused;','weld'),('remove_slivers(&mut result, finish.tolerance, &mut active);','sliver'),('fix_mesh_t_junctions(&mut result, coincidence, &active, &seam_edges);','seams'),('remove_duplicate_triangles(&mut result);','dedup')]:
 s=s.replace(before,before+' dump!("'+name+'");',1)
f.write_text(s)
main=(p/'graph.rs').read_text()
main=main[:main.index(' let center=')]+'''
 let mut e=Evaluator::new();let mut g=Graph::new();
 let mut m=stock;
 for op in tools{
 let id=g.push(op).unwrap();let tool=e.mesh(&g,id,None).unwrap();
 emit("before",&m);emit("tool",&tool);
 let diag=m.bounding_box().union(tool.bounding_box()).size().length().max(1.);
 let tol=(diag*1e-6).clamp(1e-5,1e-3);
 let (out,r)=boolean::mesh_boolean_report(&m,&tool,BoolOp::Difference,boolean::FinishParams{tolerance:tol});
 println!("report\\t{r:?}"); emit("out",&out);m=out;
 }
}
'''
(d/'main.rs').write_text((d/'lib.rs').read_text()+main)
