from pathlib import Path
p=Path('crates/engine/src/finish.rs')
s=p.read_text().replace('        if round {\n            // A round can leave','''        if size==1.98 && mesh.tags.contains(&crate::topology::ROUND) {
          eprintln!("CHAIN {:?} {}", c.shape,c.points.len());
          for p in c.points.iter().take(55){eprintln!("Pt {:.8} {:.8} {:.8}",p.x,p.y,p.z)}
          for ring in tool.vertices.chunks_exact(5).take(55){eprintln!("sect {}",ring.iter().map(|p|format!("{:.7} {:.7} {:.7}",p.x,p.y,p.z)).collect::<Vec<_>>().join("   "));}
        }
        if round {
            // A round can leave''')
p.write_text(s)
