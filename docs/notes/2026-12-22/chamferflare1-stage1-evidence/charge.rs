
/// Trial D. Keep the cutter. Where the end planes do not support the
/// entire stock, charge a prism out to both extremes of the stock.
pub(crate) fn charge(mesh:&TriMesh,c:&EdgeChain,size:f64,round:bool)->[f64;2]{
    if c.concave||!matches!(c.shape,EdgeShape::Line{..}){return [0.;2]}
    if let Some(e)=ends(mesh,c,size,round){return [e.volume,e.area]}
    let a=c.points[0];
    let b=*c.points.last().unwrap();
    let axis=(b-a).normalize();
    let (mut left,mut right)=(0f64,0f64);
    for &i in mesh.triangles.iter().flatten(){
        let p=mesh.vertices[i as usize];
        left=left.max((a-p).dot(axis));
        right=right.max((p-b).dot(axis));
    }
    if left+right<=1e-7{return [0.;2]}
    let t=if round {size*(0.5*c.bend_deg.to_radians()).tan()}else{size};
    let dv=(left+right)*t*t/2.;
    let da=crate::finish_spread::area_and_edges(mesh)[0]+t*t+4.*t*(left+right);
    [dv,da]
}
