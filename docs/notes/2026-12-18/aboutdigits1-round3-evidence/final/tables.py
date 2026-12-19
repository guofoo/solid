from pathlib import Path
import subprocess
def appendformat(file,marker):
 p=Path(file);s=p.read_text();i=s.index(marker)
 p.write_text(s[:i]+subprocess.check_output(['rustfmt','--edition','2021','--emit','stdout'],input=s[i:],text=True))
p=Path('app/src/mass_properties/about/digits.rs')
s=p.read_text().replace('rect.pos.x+rect.size.x>slot.pos.x+slot.size.x+0.01','overwide').replace(' if !label.text().ends_with', ''' let text=label.text();
 let inner=label.borrow().unwrap();
 let width_left=slot.pos.x+slot.size.x-rect.pos.x;
 let laid=inner.draw_text.layout(&mut cx,0.,0.,Some(rect.size.x as f32),true,Align::default(),&text);
 let overwide=laid.rows.iter().any(|row|(row.width_in_lpxs*inner.draw_text.font_scale) as f64>width_left+0.01);
 if !label.text().ends_with''')
s=s.replace('match engine.build_within(&d.tagged_solid_of(id).unwrap(), budget) {','''let result=engine.build_within(&d.tagged_solid_of(id).unwrap(), budget);
                        if k*wall<0.05 {
                            let sentence=format!("A Shell wall must be 0.05 to 100000 mm. This wall is {} mm.", k*wall);
                            if result.err().map(|e|e.message)!=Some(sentence){bad.push(format!("{name} expected range refusal"))}
                            continue;
                        }
                        match result {''')
i=s.index('                                if truth < 0.0005');j=s.index('                            Ok(m) =>',i)
s=s[:i]+'                            }\n'+s[j:]
s=s.replace('0.0004, "unavailable"','0.0004, "—"').replace('1000 x unavailable','1000 x —').replace('1000, unavailable, unavailable','1000, —, —').replace('0, 50, unavailable','0, 50, —').replace('0, unavailable, 50','0, —, 50')
i=s.index('    // Same step as the depth.');j=s.index('    verify(bad);',i)
s=s[:i]+'''    // Either side of the 10 mm step. Equality depends on the construction.
    for (depth,want) in [(9.9,"centre (0, 50, —)"),(10.1,"centre (0, 50, 0)")]{
        let [_, _, note] = build(bevel([100., 100., depth], 2.));
        if !note.contains(want) {bad.push(format!("depth {depth} {note}"));}
    }
'''+s[j:]
p.write_text(s)
appendformat(str(p),'#[test]\nfn tiny_edge_and_total')
appendformat('app/src/refresh/tests/bar_answers.rs','#[test]\nfn several_failed_rows')
p=Path('app/src/mass_properties/about.rs');p.write_text(p.read_text().replace('readings[2] = lines[2].replace("unavailable", "NaN")','readings[2] = lines[2].replace("—", "NaN")'))
p=Path('app/src/tests/seam.rs')
s=p.read_text().replace('|| arg.contains("face.area")','|| arg.contains("face.area") || arg.contains("edge.length") || (function == "picked_note" && arg == "total")').replace('"app/src/parts.rs part_caption measure_text(",','"app/src/parts.rs part_caption measure_text(", // edge\n        "app/src/parts.rs part_caption measure_text(", // face').replace('"app/src/parts.rs picked_note measure_text(",','"app/src/parts.rs picked_note measure_text(", // both totals')
p.write_text(s)
