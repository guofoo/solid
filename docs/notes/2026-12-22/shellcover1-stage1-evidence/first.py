from pathlib import Path
p=Path("crates/engine/src/mesh_engine.rs")
s=p.read_text()
old='                crate::finish::open_shell(graph, source, *thickness, p.normal)?'
assert s.count(old)==1
p.write_text(s.replace(old,'''                // Trial. Keep the sampled cavity and its opening prism in the stock frame.
                let b = input.bounding_box();
                let near = |lo: f64, hi: f64| lo.max(0.) + hi.min(0.);
                let shift = [near(b.min.x, b.max.x), near(b.min.y, b.max.y), near(b.min.z, b.max.z)];
                let move_by = |graph: &mut csg::Graph, source, at| {
                    push(graph, csg::Op::Transform { source, at, rotate: [0.; 3], scale: [1.; 3] })
                };
                let local = move_by(graph, source, shift.map(|x| -x))?;
                let shell = crate::finish::open_shell(graph, local, *thickness, p.normal)?;
                move_by(graph, shell, shift)?'''))
