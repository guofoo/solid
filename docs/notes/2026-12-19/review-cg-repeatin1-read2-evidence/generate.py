from pathlib import Path
s=Path("probe.rs").read_text().replace('eed457b2/tools','8ad485e5/tools').replace('    let mut n = 0;\n    for path in include_str!("files").lines() {','''    let jobs=std::sync::Mutex::new(include_str!("files2").lines());
    std::thread::scope(|scope|{for _ in 0..4 {scope.spawn(||{let e=&mut E::new();loop{let Some(path)=jobs.lock().unwrap().next() else{break};''').replace('        n += 1;\n        println!("FILE','        println!("FILE').replace('    println!("FILES {n}");','    });}});')
s=s[:s.index('            "HoleFace" => m.face_at')]+'''            "HoleFace" | "UpToFace" | "Project" | "SketchFaceExtrude" => {
                let z=match k{"HoleFace"=>p[2]-4.,"UpToFace"=>-1000.,_=>p[2]+3.};
                let heights=[-1.63,-1.35,0.04,1.35,1.63].map(|x|height(m,p[0]+x,p[1]+0.12));
                let vertical=[-1.63,-1.35,1.35,1.63].map(|y|height(m,p[0]+0.13,p[1]+y));
                if label.starts_with("only/") && matches!(k,"Project"|"SketchFaceExtrude"){
                let mut bounds=[[1e6_f64;2],[-1e6_f64;2]];
                for (_,tri) in m.face_triangles(){if tri.iter().all(|v|(v[2]-p[2]-3.).abs()<1e-5){for v in tri{for i in 0..2{bounds[0][i]=bounds[0][i].min(v[i]);bounds[1][i]=bounds[1][i].max(v[i]);}}}}
                println!("CAP {label} {bounds:.4?}");}
                detail=format!("{heights:.4?} {vertical:.4?}");
                heights.iter().chain(&vertical).zip([p[2],z,z,z,p[2],p[2],z,z,p[2]]).all(|(a,b)|(a-b).abs()<0.0001)
            },
'''+s[s.index('            "Shell" => m.face_at'):]
s=s.replace('"sweep" => sweep(&mut e),','''"sweep" => sweep(&mut e),
            "knobs"=>knobs(),"seedhole"=>seedhole(&mut e),"sidecheck"=>sidecheck(&mut e),"pause"=>pause(&mut e),"interrupted"=>interrupted(&mut e),"law" => law(&mut e),
            "piece" => piece::generate(),
            "track"=>tracked(&mut e),''')
t=Path('8ad485e5/crates/model/tests/repeatin1.rs').read_text()
s+='\nmod piece {\n'+t[t.index('use solid_engine::'):t.index('fn build_exact')].replace('../../../tools','8ad485e5/tools')
for f in ['build_exact','to_local','make_plate','linear_x']:
 i=t.index('fn '+f+'(');s+=t[i:t.index('\n}',i)+3]
i=t.index('let mut doc = Document::new();',t.index('fn split_face_piece_beside'))
s+='pub fn generate(){let mut engine=MeshEngine::new();'+t[i:t.index('// Hand volumes:',i)].replace('let ms = build_exact','super::file(&doc,"piece-pre");let ms = build_exact')+'super::file(&doc,"piece-hole");}}\n'
Path('reread.rs').write_text(s+Path('law.rs').read_text())
