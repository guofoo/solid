from pathlib import Path
p=Path('crates/engine/src/finish/rails.rs')
s=p.read_text()
s=s.replace('pub(super) fn complete(&self, mesh: &TriMesh) -> bool {','''pub(super) fn complete(&self, mesh: &TriMesh, size: f64) -> bool {
        // At the feature-edge weld the first chord and rail can share
        // a vertex. Require the contact on the surface to weld precision;
        // chain_still_on_mesh checks the actual displacement independently.
        if size < 1e-4 {
            let p = self.point;
            return super::mesh_distance_below(mesh, [p.x, p.y, p.z], 1e-5);
        }''')
s=s.replace('&& p.iter().any(|v|v.dot(self.inward)>0.)','&& p.iter().any(|v|v.dot(self.inward)>EPS && v.cross(self.inward).length()<=EPS)')
p.write_text(s)
p=Path('crates/engine/src/finish.rs')
p.write_text(p.read_text().replace('rail.complete(result)','rail.complete(result, size)'))
