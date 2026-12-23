from pathlib import Path
p=Path(__file__).parent
s=(p/'w3_control.rs').read_text()
s=s.replace(' let next=std::sync::atomic', ''' let mut marked=std::fs::File::create(format!("{}/{}.marked",tables_dir(),tag())).unwrap();
 for (i,s) in cases.iter().enumerate(){
   if format!("{s:?}").contains("Chamfer"){ writeln!(marked,"{i}").unwrap(); }
 }
 let next=std::sync::atomic''').replace(' for route in ["final","mesh"]{',''' if !format!("{s:?}").contains("Chamfer"){continue;}
 for route in ["final","mesh"]{''')
(p/'select.rs').write_text(s)
