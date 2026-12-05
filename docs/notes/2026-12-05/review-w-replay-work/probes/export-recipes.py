from pathlib import Path
import sys,subprocess,os,json
r=Path(__file__).resolve().parents[1];src=(r/'probes/worker-head.rs').read_text().split('fn inspect(')[0]+r'''
fn export(folder:&Path,i:usize,name:&str,s:&Solid,at:[f64;3],rot:[f64;3]){
 let mut f=solid_engine::StepFile::default();f.set_product(name);
 if let Err(e)=f.add(name,s,at,rot){println!("NO\t{name}\t{e}");return;}
 match f.finish(){Ok(b)=>{let path=folder.join(format!("{i:03}.step"));std::fs::write(&path,b).unwrap();println!("OK\t{name}\t{}",path.display());},Err(e)=>println!("NO\t{name}\t{e}")};
}
fn main(){
 let args:Vec<_>=std::env::args().collect();let folder=Path::new(&args[2]);std::fs::create_dir_all(folder).unwrap();
 if args[1]=="author"{for (i,(n,s,_,_)) in rows().into_iter().enumerate(){export(folder,i,&format!("E/{n}"),&s,[0.;3],[0.;3]);}}else{
 for (i,l) in std::fs::read_to_string(&args[1]).unwrap().lines().enumerate(){let f:Vec<_>=l.split('\t').collect();let id=f[2].parse().unwrap();let doc=Document::open(Path::new(f[1])).unwrap();let n=if f[0].contains("handle-and-funnel"){format!("{}#{}",f[0],id)}else{f[0].to_owned()};
 if let Some(s)=doc.tagged_solid_of(id){let it=doc.item(id).unwrap();export(folder,i,&n,&s,it.position,it.rotation);}}
 }}
'''
p=r/'probes/export-recipes.rs';p.write_text(src)
subprocess.run([sys.executable,r/'probes/link-head.py',p,r/'export-recipes'],env=dict(os.environ,CARGO_MANIFEST_DIR=str(Path('crates/model').resolve())),check=True)
