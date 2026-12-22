from pathlib import Path
import difflib
d=Path(__file__).parent
p='crates/model/tests/shell_documents/moves.rs'
s=Path(p).read_text()
r=s.replace('    let copies = Solid::Pattern','''    // Bottom, rim and inner floor together have twice the footprint.
    // The inset loses 8t of perimeter. Place and Shell each round all
    // three coordinates once, in addition to the integral at this reach.
    let l_area = 2. * 32_000_000. + 28_000. * 4000. + (28_000. - 8. * t) * (4000. - t);
    let end = [at[0].abs() + x, at[1].abs() + y, at[2].abs() + h];
    let corner = end.iter().map(|v| v * v).sum::<f64>().sqrt();
    let l_allowance = f64::EPSILON * (4. * end[0] + corner) * l_area;
    let copies = Solid::Pattern''').replace('shelled, l_volume, 0.01','shelled, l_volume, shown_step(l_allowance)').replace('        if matches!(solid, Solid::Pattern { .. }) {','''        if matches!(solid, Solid::Shell { .. }) && (v.error - l_allowance).abs() > 1e-12 * l_allowance {
            bad.push(format!("{what}: error {} expected {l_allowance} at step {step}", v.error));
        }
        if matches!(solid, Solid::Pattern { .. }) {''')
(d/'moves.patch').write_text(''.join(difflib.unified_diff(s.splitlines(True),r.splitlines(True),'a/'+p,'b/'+p)))
t=(d/p).read_text()
(d/p).write_text(t[:t.index('/// N-666')]+r[r.index('/// N-666'):].replace('.build_within(','.logged(').replace('        let v = m.shown_volume(0.);','        println!("HAND\\t{hand}\\t-\\t{what}");\n        let v = m.shown_volume(0.);')+'\nuse crate::Record as _;\n')
