from pathlib import Path
p=Path('vendor/csg_brep/src/topology/brep/p5.rs')
s=p.read_text()
a='    let deleted = deleted.ok_or_else(|| SolidError::null_pointer(OP))?;'
assert s.count(a)==1
p.write_text(s.replace(a,a+'''
    let p = b.vertex(survivor)?.point;
    let q = b.vertex(deleted)?.point;
    if p.x>69.94 && p.y.abs()<0.051 && p.z>39.94 && p.z<39.999 && p.distance(q)>1e-6 {
        eprintln!("GLUE {survivor:?} {p:?} {deleted:?} {q:?} {}",std::backtrace::Backtrace::force_capture());
    }
'''))
p=Path('vendor/csg_brep/src/topology/vertex.rs')
s=p.read_text()
a='    b.vertex_mut(v)?.point = new_point;'
p.write_text(s.replace(a,'''    if new_point.y.abs()<0.051 && new_point.x>69.94 && new_point.z>39.94 && new_point.z<39.999 {
        eprintln!("WRITE {v:?} {new_point:?} {}",std::backtrace::Backtrace::force_capture());
    }
'''+a))
