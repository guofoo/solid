/// A closed surface with paired edges can still pass through itself.
/// Test the finish here, before any later feature uses it as stock.
/// The tessellator may give the same point separate indices on either
/// side of a seam. Match those corners as acceptance::surface does.
pub(crate) fn finish_crosses_itself(mesh: &TriMesh) -> bool {
    use makepad_csg_mesh::bvh::Bvh;
    let mut points = std::collections::HashMap::new();
    let mut joined = TriMesh::with_capacity(mesh.vertices.len(), mesh.triangles.len());
    let indices: Vec<_> = mesh.vertices.iter().map(|&p| {
        let key = [p.x, p.y, p.z].map(|x| (x as f32 + 0.).to_bits());
        *points.entry(key).or_insert_with(|| {
            let i = joined.vertices.len() as u32;
            joined.vertices.push(p);
            i
        })
    }).collect();
    joined.triangles.extend(mesh.triangles.iter().map(|t| t.map(|i| indices[i as usize])));
    !Bvh::build(&joined).self_intersections(1).is_empty()
}

