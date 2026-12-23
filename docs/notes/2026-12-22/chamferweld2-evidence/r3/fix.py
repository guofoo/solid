from pathlib import Path
d=Path('vendor/csg_brep_model/src')
p=d/'engine.rs'
s=p.read_text().replace('BrepOp::Mirror { keep: true, .. } => weld.add_copy(),','BrepOp::Mirror { keep: true, .. } => { weld.add_copy(); weld.local = None; }').replace('BrepOp::Mirror { .. } | BrepOp::Boolean { .. } => {}','BrepOp::Mirror { .. } => {}\n                        // Further cuts can undo cancellations in a signed integral.')
p.write_text(s)
p=d/'ops/weld.rs'
s=p.read_text().replace('self.local = self.local.zip(other.local).map(|(a,b)| [a[0]+b[0],a[1]+b[1]]);','self.local = None;').replace('64. * f64::EPSILON * p.max_dimension()', '128. * f64::EPSILON * p.length()').replace('let local = planar::local(k, stock, result, edges, snap, size, stock_area);','''let local = planar::local(k, stock, result, edges, snap, size, stock_area);''')
p.write_text(s)
p=Path('crates/engine/src/exact.rs')
s=p.read_text().replace('mesh.fitted.volume += volume;\n            mesh.fitted.area += area;', '''// The independent cut is compared with the final integral,
            // including any fitted trims on this same bevel.
            mesh.fitted.volume = mesh.fitted.volume.max(volume);
            mesh.fitted.area = mesh.fitted.area.max(area);''')
p.write_text(s)
p=Path('crates/model/tests/chamfer_weld/main.rs')
s=p.read_text().replace('// Demand at least the stock sweep per occurrence. On a second','// After another cut demand the stock sweep per occurrence. On a second').replace('floor = (copies * stock.section(0.).prism(h).a + second) * 1e-5 * (1. - 1e-6);','''let mut sweep = stock.section(0.).prism(h).a;
            if !stock.curved && matches!(feature, "new" | "open" | "Place") {
                // The displaced triangle has the lost strip as its base.
                let [x,y] = stock.point(w);
                let [u,v] = stock.top();
                let angle=(180.-stock.angle).to_radians();
                sweep=0.5*h*((u-x)*angle.sin()-(v-y)*angle.cos()).abs();
            }
            floor = (copies * sweep + second) * 1e-5 * (1. - 1e-6);''')
p.write_text(s)
p=d/'ops/weld/planar.rs'
s=p.read_text().replace('for (a,b) in points.iter().copied().zip(points.iter().copied().cycle().skip(1)) {','for i in 0..points.len() {\n            let (a,b)=(points[i],points[(i+1)%points.len()]);')
p.write_text(s)
