from pathlib import Path
p=Path('crates/engine/src/finish/rails.rs')
s=p.read_text().replace('        mesh.triangles.iter().any(|tri| {','        let ok = mesh.triangles.iter().any(|tri| {').replace('        })\n    }\n}', '''        });
        if !ok {
          eprintln!("CHECK {size} p {:?} normal {:?} inward {:?}",self.point,self.normal,self.inward);
          for tri in &mesh.triangles{
            let p=tri.map(|i|mesh.vertices[i as usize]-self.point);
            if p.iter().any(|v|v.length()<size*0.01){eprintln!("facet {p:?}");}
          }
        }
        ok
    }
}''',1)
p.write_text(s)
