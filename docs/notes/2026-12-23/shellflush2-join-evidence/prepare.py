import os,pathlib
s=pathlib.Path(os.environ['S'])
work=pathlib.Path('vendor/csg_brep/src/offset/offset_executive')
target=s.parent/'kernel/src/offset/offset_executive'
for filename in ['p2.rs','step_gaps.rs','inset_mitre.rs']:
    src=(work/filename).read_text()
    if filename=='p2.rs':
        src=src.replace('&& self.operation() == OffsetOperation::SolidOffset\n                && self.inset()', '''&& (self.operation() == OffsetOperation::SolidOffset || std::env::var("DROP_GUARD").as_deref()==Ok("operation"))
                && (self.inset() || std::env::var("DROP_GUARD").as_deref()==Ok("inset"))''')
        assert 'DROP_GUARD' in src
    if filename=='step_gaps.rs':
        src=src.replace('let sv = b.vertex(v)?.point;', 'eprintln!("GAP {}", end.distance(start)); let sv = b.vertex(v)?.point;')
    if filename=='inset_mitre.rs':src+='\n'+(s/'guards.rs').read_text()
    (target/filename).write_text(src)
