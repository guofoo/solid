from pathlib import Path
d=Path("crates/engine/src")
p=d/'exact.rs'
s=p.read_text().replace('mod acceptance;', 'mod acceptance;\nmod span;').replace('stock, source, edges, size, stop)', 'stock, source, edges, size, false, stop)').replace('built.volume, size, plan.length','built.volume, plan.allowance')
p.write_text(s)
p=d/'exact/recipe.rs'
s=p.read_text().replace('every_edge, length, sel: edges','every_edge, length, allowance, sel: edges').replace('body, source, edges, size, stop)?','body, source, edges, size, matches!(solid, Solid::Fillet { .. }), stop)?').replace('finish_volume(before, after, size, length)','finish_volume(before, after, allowance)').replace('    pub length: f64,','    pub length: f64,\n    pub allowance: f64,')
s=s.replace('    size: f64,\n    stop: &dyn Fn() -> bool,\n) -> Result<FinishPlan','    size: f64,\n    round: bool,\n    stop: &dyn Fn() -> bool,\n) -> Result<FinishPlan')
s=s.replace('    let mut length = 0.;\n    if !edges','    let mut length = 0.;\n    let mut allowance = 0.;\n    if !edges').replace('            length += chain.info.length;', '''            length += chain.info.length;
            if composite {
                allowance += super::span::allowance(&chain.ids, &entities, &picked.planes, size, round)
                    .unwrap_or(size * size * chain.info.length);
            }''')
s=s.replace('every_edge, length, sel, runs','every_edge, length, allowance, sel, runs')
p.write_text(s)
p=d/'exact/acceptance.rs'
s=p.read_text()
s=s[:s.index('/// Allow one square')]+'''/// Sum of section × strip span for straight cuts between planes,
/// one square of side s per unit of edge elsewhere.
pub(super) fn finish_volume(before: f64, after: f64, allowance: f64) -> Result<(), BuildError> {
'''+s[s.index('    let delta = (after - before)'):]
s=s.replace('delta <= size * size * length','delta <= allowance').replace(', 1., 20.).is_',', 20.).is_')
p.write_text(s)
