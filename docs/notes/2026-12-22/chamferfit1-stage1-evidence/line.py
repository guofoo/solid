from pathlib import Path
p=Path('vendor/csg_brep/src/intersect/curve_class/p5.rs')
s=p.read_text().replace('        if dist < cc_vtx_xsect_tol {','''        if std::env::var_os("FIT_TRACE").is_some() && dist > 1e-12 && dist < 0.001 {
            eprintln!("SNAP {source_zone} {vtx_zone} {dist} {cc_vtx_xsect_tol}");
        }
        if dist < 0.5 * cc_vtx_xsect_tol {''')
p.write_text(s)
