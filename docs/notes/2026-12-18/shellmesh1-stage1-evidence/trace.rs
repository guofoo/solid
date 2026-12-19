fn trace(name:&str,m:&TriMesh){
 println!("{}\t{:?}\t{:?}\t{:?}",name,m.vertices.iter().map(|p|[p.x,p.y,p.z]).collect::<Vec<_>>(),m.triangles,m.tags);
}
