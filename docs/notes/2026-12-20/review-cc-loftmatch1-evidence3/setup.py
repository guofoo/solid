from pathlib import Path
import os,sys,shutil
base=Path(os.environ['REVIEW'])
for name in ['MAIN','TREE']:
 tree=Path(os.environ[name]); src=tree/'crates/engine/src'; ex=tree/'crates/model/examples/review_cc3_probe.rs'
 for f in ['sections.rs','lib.rs']:
    dest=src/f; bak=base/(name+'-'+f)
    if sys.argv[1]=='add':
        if not bak.exists():shutil.copyfile(dest,bak)
        s=bak.read_text()
        if f=='sections.rs':
            a='    crate::mesh_engine::push(graph, csg::Op::Mesh { mesh: std::sync::Arc::new(mesh) })'
            assert s.count(a)==1
            s=s.replace(a,'    if crate::review_cc3_capture::save(&mesh) { return Err(BuildError::new("captured")); }\n'+a)
        else:s+='\npub mod review_cc3_capture;\n'
        dest.write_text(s)
    else:shutil.copyfile(bak,dest)
 for f in [src/'review_cc3_capture.rs',ex]:
    if sys.argv[1]=='add':shutil.copyfile(base/f.name,f)
    else:f.unlink(missing_ok=True)
