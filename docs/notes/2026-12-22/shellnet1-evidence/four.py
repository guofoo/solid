from pathlib import Path
import os
d=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=(d/'refined.rs').read_text()
i=s.index('        let mut src =',s.index('    fn bevel_at('))
j=s.index('        let top_edge =',i)
s=s[:i]+s[i:j].replace('let mut src','let src')+'''        bevel_on(k, src)
    }

    fn bevel_on(
        k: &mut Kernel,
        mut src: Body,
    ) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
'''+s[j:]
i=s.index('    // Keep the generator, its axis')
s=s[:i]+(d/'four.rs').read_text()+s[i:]
p.write_text(s)
