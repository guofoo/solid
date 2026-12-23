import os,pathlib
root=pathlib.Path('crates/engine/src')
p=root/'topology.rs'
p.write_text(p.read_text().replace('fn straight(o:', 'pub(crate) fn straight(o:'))
p=root/'shell.rs'
src=(pathlib.Path(os.environ['P'])/'h-shallow.rs').read_text()
src=src[:src.index('    if sections.len()')] + '''    if sections.len() < 2 || !sections.iter().all(|s| s.profile.outlines.iter().all(crate::topology::straight)) {
        return false;
    }
''' +src[src.index('    let n = mesh'): ]
src=src.replace('[a,b,c,d] = [i,j,i+n,j+n]','[a, b, c, d] = [i, j, i + n, j + n]').replace('2*i..2*i+2','2 * i..2 * i + 2').replace('[[a,b,d],[a,d,c]]','[[a, b, d], [a, d, c]]').replace('2*i','2 * i').replace('i+n','i + n')
s=p.read_text().replace('pub(super) fn exact_shell(',src+'\npub(super) fn exact_shell(')
s=s.replace('    let (inner, planar) = if let Some(tool)', '    let mut source = source;\n    let (inner, planar) = if let Some(tool)')
s=s.replace('''        if planar || (open.len() <= 1 && display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some())) {''','''        let flat = planar || (open.len() <= 1 && display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some()));
        let panels = !flat && convex_panels(solid, mesh, stop);
        if flat || panels {
            if panels {
                // The outer faces also need the proof for the display integral.
                source = push(graph, Op::Tag { source, tag: crate::topology::PLANAR })?;
            }''')
p.write_text(s)
