from pathlib import Path
import sys
p=Path(__file__).parent
base=Path('crates/engine/src')
def edit(name,x,y):
 f=base/name;t=f.read_text();assert x in t,x;f.write_text(t.replace(x,y))
trial=sys.argv[1]
if trial=='E':
 (base/'flare.rs').write_text((p/'flare.rs').read_text())
 edit('lib.rs','mod finish_spread;', 'mod finish_spread;\nmod flare;')
 edit('exact/recipe.rs','length, sel: edges, ..','length, sel: edges, runs')
 edit('exact/recipe.rs','super::acceptance::finish_volume(before, after, size, length)?;', '''let length = crate::flare::length(&input, &runs, size, matches!(solid, Solid::Fillet { .. }), length, before, after);
                super::acceptance::finish_volume(before, after, size, length)?;''')
 edit('exact.rs','if plan.composite && acceptance::finish_volume(stock_volume, built.volume, size, plan.length)', '''let limit = crate::flare::length(&plan.input, &plan.runs, size, false, plan.length, stock_volume, built.volume);
        if plan.composite && acceptance::finish_volume(stock_volume, built.volume, size, limit)''')
if trial=='T':
 edit('finish.rs','    let mut tool = cad::extrude(&[region], a.distance(b)', '''    // Trial T. Let the stock clip the tool, only between supporting
    // planes. A boss ending against a wall must still stop at that wall.
    if crate::flare::trial("T") {
        if let Some(ends) = crate::flare::ends(mesh, c, size, matches!(op, cad::EdgeOp::Fillet(_))) {
            if ends.reach != [0.; 2] && crate::flare::trial("shared") { eprintln!("DIFF T"); }
            if ends.reach[0] > 0. { before = ends.reach[0] + 0.02; }
            if ends.reach[1] > 0. { after = ends.reach[1] + 0.02; }
        }
    }
    let mut tool = cad::extrude(&[region], a.distance(b)''')
if trial=='D':
 edit('mesh_engine.rs','    uncertain: bool,\n    /// Every body the blend','    end_charge: [f64; 2],\n    uncertain: bool,\n    /// Every body the blend')
 edit('mesh_engine.rs','    Ok(CheckedBlend { node: blend.node,','''    let mut end_charge = [0.; 2];
    if crate::flare::trial("D") {
        for c in &blend.chains {
            let [dv, da] = crate::flare::charge(&mesh, c, size, round);
            if (dv != 0. || da != 0.) && crate::flare::trial("shared") { eprintln!("DIFF D"); }
            end_charge[0] += dv;
            end_charge[1] += da;
        }
    }
    Ok(CheckedBlend { end_charge, node: blend.node,''')
 edit('mesh_engine.rs','if cut.uncertain { picks.spread.blend(&cut.stock, &cut.result, cut.change); }','''if cut.uncertain { picks.spread.blend(&cut.stock, &cut.result, cut.change); }
            picks.spread.volume += cut.end_charge[0];
            picks.spread.area += cut.end_charge[1];''')
 with open(base/'flare.rs','a') as f:f.write((p/'charge.rs').read_text())
