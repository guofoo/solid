from pathlib import Path
p=Path('vendor/csg_brep/src/topology/vertex.rs')
s=p.read_text()
a='    b.vertex_mut(v)?.point = new_point;'
assert s.count(a)==1
p.write_text(s.replace(a,'''    if (new_point.y.abs()-0.05).abs()<1e-8 && new_point.x>69.94 && new_point.z>39.951 && new_point.z<39.993 {
        eprintln!("WRITE {v:?} {new_point:?} {}",std::backtrace::Backtrace::force_capture());
    }
'''+a))
