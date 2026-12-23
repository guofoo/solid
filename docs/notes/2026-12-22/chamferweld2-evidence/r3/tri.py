from pathlib import Path
p=Path('crates/engine/src/exact.rs')
s=p.read_text().replace('        acceptance::surface(&mesh, volume, area, recipe::CHORD)?;', '''        eprintln!("ACCEPT {volume:?} lost={} {:?} {}",mesh.lost_display_facets,acceptance::surface(&mesh, volume, area, recipe::CHORD),mesh.indices.len());
        acceptance::surface(&mesh, volume, area, recipe::CHORD)?;''').replace('            return Err(BuildError::refused("An exact face has no triangles."', '            eprintln!("EMPTY FACE {volume}");return Err(BuildError::refused("An exact face has no triangles."')
p.write_text(s)
p=Path('crates/engine/src/exact/acceptance.rs')
s=p.read_text().replace('if normal == [0.; 3] {','if normal == [0.; 3] {eprintln!("ZERO {:?}",[a,b,c]);').replace('_ => return Err(invalid()),','_ => {eprintln!("EDGE {a} {b}"); return Err(invalid())},').replace('if edges.values().any(|&v| v != 0) {','if edges.values().any(|&v| v != 0) {eprintln!("OPEN {:?}",edges.iter().filter(|(_,v)| **v!=0).take(8).collect::<Vec<_>>());')
p.write_text(s)
p=Path('crates/model/tests/chamfer_weld/contact.rs')
s=p.read_text().replace(' let path=self.place',' if !name.starts_with("ang150"){return}\n let path=self.place')
p.write_text(s)
