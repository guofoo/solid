from pathlib import Path
import sys,os
P=Path(os.environ['P'])
def edit(f,old,new):
 p=Path(f)
 b=P/('clean-'+p.name)
 if sys.argv[1]=='remove':
    p.write_bytes(b.read_bytes())
    return
 b.write_bytes(p.read_bytes())
 s=p.read_text()
 for a,z in zip(old,new):
    assert a in s,a
    s=s.replace(a,z,1)
 p.write_text(s)

edit('crates/engine/src/shell.rs',['    // Polar dual:', '    let dual = push', '    let erode = |graph:', '    let inner = push(graph, Op::Tag'],
['    eprintln!("WALL");\n    // Polar dual:', '    let normals_count = normals.len();\n    let dual = push','    eprintln!("COST {} {} {} {}",tools.len(),normals_count,offsets.len()*3,tools.len()*offsets.len()*3);\n    let erode = |graph:','    eprintln!("SUBTRACT");\n    let inner = push(graph, Op::Tag'])
edit('crates/model/tests/shell_documents/steps.rs',['let mesh = e\n                            .build_within(&recipe, Duration::from_secs(120))\n                            .unwrap_or_else(|err| panic!("{case} {}", err.message));\n                        super::table::check(&mesh, expected, &case);'],[r'''eprintln!("CASE\t{stock:?}\t{step:?}\t{t}\t{both}\t{route}\t{}\t{}",expected.0,expected.1);
                        match e.build_within(&recipe, Duration::from_secs(120)){
                            Err(err)=>eprintln!("ERR\t{}",err.message),
                            Ok(m)=>{
                                let v=m.shown_volume(0.);let a=m.shown_area(0.);
                                eprintln!("OK\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{}",m.exact,v.value,a.value,v.shown(),a.shown(),solid_engine::shown_step(v.error),solid_engine::shown_step(a.error));
                            }
                        }'''])
edit('crates/engine/tests/shell_flat/table.rs',['    for (label, reading, expected) in ['],[r'''    eprintln!("FLAT\t{case}\t{}\t{}\t{v}\t{a}",mesh.shown_volume(0.).value,mesh.shown_area(0.).value);
    for (label, reading, expected) in [ '''])
edit('crates/engine/tests/shell_flat/places.rs',['                                built += 1;'],[r'''                                eprintln!("FLAT\t{label}\t{}\t{}\t{}\t{}",m.shown_volume(0.).value,m.shown_area(0.).value,hand.figures[0],hand.figures[1]);
                                built += 1;'''])
