from pathlib import Path
p=Path('crates/engine/src/finish.rs')
s=p.read_text().replace('        if round {\n            // A round can leave', '''        if !round && !c.concave && !c.closed && matches!(c.shape,cad::EdgeShape::Curve) && mesh.tags.contains(&crate::topology::ROUND) {
            let eta=(size*0.02).max(0.005);
            for ring in tool.vertices.chunks_exact_mut(5){
                let step=(ring[4]-ring[3]).normalize()*(eta*0.99);
                ring[3]=ring[3]+step;
                ring[4]=ring[4]-step;
            }
        }
        if round {
            // A round can leave''')
p.write_text(s)
