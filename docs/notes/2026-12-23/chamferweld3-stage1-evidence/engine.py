from pathlib import Path
import difflib,os
def trial(name,path,search,replace):
 s=Path(path).read_text();assert s.count(search)==1
 t=s.replace(search,replace)
 (Path(os.environ['D'])/(name+'.diff')).write_text(''.join(difflib.unified_diff(s.splitlines(True),t.splitlines(True),'a/'+path,'b/'+path)))
trial('B','crates/engine/src/exact.rs','            mesh.fitted.area += weld.area + d * (mesh.fitted.edges + 6. * d * source.triangle_count() as f64);','''            let strips = weld.area + d * (mesh.fitted.edges + 6. * d * source.triangle_count() as f64);
            mesh.fitted.area += strips;
            if weld.local.is_none() {
                // |n_z| <= 1. About the box midpoint the vector of
                // first-moment integrands is z n_z (x, y, z/2).
                let [x, y, z]: [f64; 3] = std::array::from_fn(|i| 0.5 * (hi[i] - lo[i]) + d);
                mesh.fitted.weld_centre += strips * z * x.hypot(y).hypot(z / 2.) / volume;
            }''')
trial('R','crates/engine/src/exact/recipe.rs','                super::acceptance::finish_volume(before, after, allowance)?;', '''                let mut limit = allowance;
                if matches!(solid, Solid::Chamfer { .. }) && super::acceptance::finish_volume(before, after, limit).is_err() {
                    // Only the new weld can pay for this removal. Decline
                    // if the stock already has a charge we cannot separate.
                    if let Ok(built) = worker.display_properties(g::eval::brep_steps(graph, blend), stop) {
                        let weld = built.chamfer_weld;
                        if weld.distance > 0. && worker.display_properties(g::eval::brep_steps(graph, source), stop)
                            .is_ok_and(|s| s.chamfer_weld.distance == 0.) {
                            let charge = weld.local.map_or(weld.volume, |p| (after - p.volume).abs() + p.volume_rounding);
                            limit += charge;
                        }
                    }
                }
                super::acceptance::finish_volume(before, after, limit)?;''')
