from pathlib import Path
p=Path('crates/engine/tests/shell_flat/places/exact_volume.rs')
s=p.read_text().replace('3_f64.sqrt() / 2. * (translation.abs() + reach) + 4. * diagonal','''// N-666. All three axes translate here. Each addition rounds
            // at its destination, independently of the stock diagonal.
            let end = [0, 1, 2].map(|k| lo[k].abs().max(hi[k].abs()));
            0.5 * end.iter().map(|x| x * x).sum::<f64>().sqrt()''')
p.write_text(s)
p=Path('crates/model/tests/shell_documents/moves.rs')
s=p.read_text()
s=s[:s.index('/// N-666, round 5')]+'''/// N-666 and N-657. The move rounds the coordinates it changes at their
/// destination. The integral also counts four roundings at the final reach.
/// This costs the distant Box and the Pattern one decimal. The step alone
/// can no longer distinguish charging one copy from adding every path.
'''+s[s.index('#[test]\nfn a_moved_exact_body'):]
s=s.replace('6.4e10, 0.01)', '6.4e10, 0.001)').replace('8e9, 0.001)', '8e9, 0.01)').replace('5760000., 0.001)', '5760000., 0.01)')
s=s.replace('hand, before) in rows','hand, expected) in rows').replace('step > before','step != expected').replace('where it wrote step {before}', 'expected step {expected}')
s=s.replace('        if !m.exact || step != expected', '''        if matches!(solid, Solid::Pattern { .. }) {
            // The last copy ends at 31 pitches plus half a box along X.
            // Its translation rounds on that axis only, at most half ε.
            let reach = 31. * 3000. + 100.;
            let area = 32. * 2. * (200. * 240. + 240. * 120. + 120. * 200.);
            let allowance = (4. + 0.5) * f64::EPSILON * reach * area;
            if (v.error - allowance).abs() > 1e-12 * allowance {
                bad.push(format!("{what}: error {} expected {allowance} at step {step}", v.error));
            }
        }
        if !m.exact || step != expected''')
p.write_text(s)
