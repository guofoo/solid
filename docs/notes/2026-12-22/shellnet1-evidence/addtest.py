from pathlib import Path
import os,subprocess
d=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/bernstein.rs')
s=p.read_text()
t=subprocess.check_output(['git','show','HEAD:'+str(p)]).decode()
p.write_text(s[:s.index('    pub(super) fn split_u')]+t[t.index('    pub(super) fn split_u'):t.index('    fn binom_exact')]+s[s.index('    fn binom_exact'):])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
i=s.index('        let mut src =',s.index('fn chamfered_cylinder_bevel_bodies('))
s=s[:i]+'''        bevel_at(k, 0.)
    }

    fn bevel_at(
        k: &mut Kernel,
        y: f64,
    ) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
'''+s[i:].replace('Point3::new(0., 0., 0.)','Point3::new(0., y, 0.)',1)
i=s.index('    /// Item D — cone')
p.write_text(s[:i]+(d/'test.rs').read_text()+s[i:])
