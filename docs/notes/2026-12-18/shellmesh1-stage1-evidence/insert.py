from pathlib import Path
import os
p=Path(os.environ["P"])
s=Path('crates/engine/src/shell.rs')
f=s.read_text()
(p/'original.rs').write_text(f)
f=f.replace('    let planar = known_planar(solid);','    trace("stock",mesh);\n    let planar = known_planar(solid);').replace('            split_cap |=','            println!("open\\t{}\\t{:?}\\t{}\\t{}",seed,pick.normal,coplanar,opened.len()-previous);\n            split_cap |=').replace('        if planar ||','        println!("split\\t{}",split_cap);\n        if planar ||').replace('    let mut tools = Vec::new();','    println!("offsets\\t{:?}",offsets.iter().map(|p|[p.x,p.y,p.z]).collect::<Vec<_>>());\n    let mut tools = Vec::new();').replace('        tools.push(push(graph, Op::Hull','        println!("tool\\t{}\\t{:?}",i,points);\n        tools.push(push(graph, Op::Hull').replace('    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: vec![inner]','    trace("inner",&*evaluator.mesh(graph,inner,Some(stop)).unwrap());\n    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: vec![inner]').replace('    let material = volume(shell);','    trace("raw",shell); println!("check\\t{}\\t{}",volume(source),volume(shell));\n    let material = volume(shell);')
s.write_text(f+(p/'trace.rs').read_text())
