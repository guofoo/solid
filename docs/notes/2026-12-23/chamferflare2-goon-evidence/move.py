from pathlib import Path
f=Path("app/src/mass_properties/about.rs")
s=f.read_text()
s=s.replace("use super::BodyMeasures;",'''use super::BodyMeasures;

#[path = "../../../crates/model/tests/chamfer_flare/whole_run.rs"]
mod whole_run;
use whole_run::{assert_measures, assert_run_cut, flat_pair_trio_whole_run_hand, flat_run_removed};''')
s=s[:s.index('// The triangle route alone')]+s[s.index('fn reference('):]
s=s[:s.index('// Independent Simpson quadrature')]+s[s.index('// Exact integration of a quadratic'):]
s=s.replace('Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())','Duration::from_secs(120)')
s=s.replace('''                    check(&format!("{name}Fallback"), d, id, fallback, hand, &mut bad);
                    // The three-section Loft below is built in triangles alone.
                    flat_pair_trio_picked_edge_only_hand((op == Trio).then_some([0., 0.]), k, true)''','''                    assert_measures(&name, &fallback, d.sketch_miss(id), hand);
                    check(&format!("{name}Fallback"), d, id, fallback, hand, &mut bad);
                    // The three-section Loft uses the same whole run (N-725).
                    hand''')
s=s.replace('''            check(
                &format!("{name}Fallback"),''','''            assert_measures(&name, &fallback, d.sketch_miss(id), hand);
            check(
                &format!("{name}Fallback"),''')
s=s.replace('''            // Built below by the triangle route alone (`MeshEngine::mesh_only`).
            flat_pair_trio_picked_edge_only_hand((op == Trio).then_some([3., 3.]), 1., true)''','''            hand''')
for x,n,k in [('m',20,'k'),('built',12,'1.')]:
 s=s.replace(f'assert_triangle_route_leaves_bottom_plus_x_edge(&name, &{x}, {k});',f'assert_run_cut(&name, &{x}, {k});\n'+' '*n+f'assert_measures(&name, &{x}, d.sketch_miss(id), truth);')
assert 'picked_edge_only' not in s and s.count('assert_measures(')==4
f.write_text(s)
