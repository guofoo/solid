from pathlib import Path
s=Path("law.rs").read_text()
s=s.replace("let expected=|whole| (if whole {count*100768.}else{100000.+count*768.})+delta(k,len,p[2]);","let cut=|whole|delta(k,len,if site==\"copy\" && !whole {8.}else{p[2]});let expected=|whole| (if whole {count*100768.}else{100000.+count*768.})+cut(whole);")
s=s.replace('100768.+delta(k,len,p[2]));\n assert!(off.set_mirror','100768.+cut(start));\n assert!(off.set_mirror')
s=s.replace('let old=d.to_json();\n for (i,b)','let old=d.to_json();file(&d,"tracked-original");\n for (i,b)')
Path('law.rs').write_text(s)
s=Path('generate.py').read_text().replace('detail=format!("{heights:.4?}', '''if label.starts_with("only/") && matches!(k,"Project"|"SketchFaceExtrude"){
                let mut bounds=[[1e6_f64;2],[-1e6_f64;2]];
                for (_,tri) in m.face_triangles(){if tri.iter().all(|v|(v[2]-p[2]-3.).abs()<1e-5){for v in tri{for i in 0..2{bounds[0][i]=bounds[0][i].min(v[i]);bounds[1][i]=bounds[1][i].max(v[i]);}}}}
                println!("CAP {label} {bounds:.4?}");}
                detail=format!("{heights:.4?}''')
Path('generate.py').write_text(s)
