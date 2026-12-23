from pathlib import Path
import difflib
d=Path(__file__).parent
p='crates/engine/tests/shell_flat/places/exact_volume.rs'
s=Path(p).read_text()
a=s.index('        let moved =')
b=s.index('        let reading',a)
r=s[:a]+'''        // A Shell lands each offset corner once, even on stock drawn in
        // place. Here a translation, when present, precedes the offset
        // and moves all three axes. Both land in the same bounding box.
        let end = [0, 1, 2].map(|k| lo[k].abs().max(hi[k].abs()));
        let landing = 0.5 * end.iter().map(|x| x * x).sum::<f64>().sqrt();
        let moved = if translation == 0. { 0. } else { landing };
        let offset = if matches!(body, Solid::Shell { .. }) { landing } else { 0. };
        let allowance = f64::EPSILON * (4. * reach + moved + offset) * m.area + 1e-11 * curved_area * diagonal;
'''+s[b:]
(d/'exact.patch').write_text(''.join(difflib.unified_diff(s.splitlines(True),r.splitlines(True),'a/'+p,'b/'+p)))
(d/p).parent.mkdir(exist_ok=True)
(d/p).write_text(r.replace('        let reading', '''        let prior = f64::EPSILON * (4. * reach + moved) * m.area + 1e-11 * curved_area * diagonal;
        println!("EXACT\\t{label}\\t{volume}\\t{reach}\\t{}\\t{moved}\\t{offset}\\t{prior}\\t{allowance}\\t{}\\t{}", m.area, shown_step(prior), shown_step(allowance));
        let reading'''))
p=d/'crates/engine/tests/shell_flat/places.rs'
s=p.read_text()
if 'mod exact_volume;' not in s:p.write_text(s+'\nmod exact_volume;\n')
