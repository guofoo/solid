from pathlib import Path
p=Path("crates/engine/src/finish.rs")
s=p.read_text().replace('use crate::{','mod rails;\n\nuse crate::{',1)
s=s.replace('pub(super) struct Blend {','pub(super) struct Blend {\n    rails: Vec<rails::Rail>,')
s=s.replace('    chains: &[cad::EdgeChain],\n    size: f64,\n    round: bool,\n) -> Result<(), BuildError> {\n    let tool','    blend: &Blend,\n    size: f64,\n    round: bool,\n) -> Result<(), BuildError> {\n    let tool')
s=s.replace('    for c in chains {\n        if chain_still','    if !blend.rails.iter().all(|rail| rail.complete(result)) {\n        return Err(crate::finish_refusal::refusal(round, size, None, None));\n    }\n    for c in &blend.chains {\n        if chain_still')
s=s.replace('    if round && count == 12','    let mut rails = Vec::new();\n    if round && count == 12').replace('Blend { node: body','Blend { rails, node: body')
s=s.replace('straight_tool(mesh, c, op, &tol)','straight_tool(mesh, c, op, &tol, &mut rails)').replace('op: cad::EdgeOp, tol: &cad::Tolerance)', 'op: cad::EdgeOp, tol: &cad::Tolerance, rails: &mut Vec<rails::Rail>)')
s=s.replace("directly, passing an end only when its plane bounds the entire stock.","directly. The faces of the stock determine where the cut ends.")
s=s.replace('    let side = if c.concave', '''    let mut reach = [0.; 2];
    if !c.concave {
        let n = points.len();
        for (i, j) in [(0, 1), (n - 1, n - 2)] {
            if let Some(rail) = rails::trace(mesh, a, b, points[i], points[j], &mut reach) {
                rails.push(rail);
            }
        }
    }
    let side = if c.concave''')
s=s.replace('    let mut tool = cad::extrude(&[region]', '''    if reach[0] > 1e-7 { before = reach[0]; }
    if reach[1] > 1e-7 { after = reach[1]; }
    let mut tool = cad::extrude(&[region]''')
p.write_text(s)
p=Path('crates/engine/src/mesh_engine.rs')
p.write_text(p.read_text().replace('check_blend_body(&result, &blend.chains','check_blend_body(&result, &blend'))
