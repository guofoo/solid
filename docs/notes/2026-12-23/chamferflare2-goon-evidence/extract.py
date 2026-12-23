from pathlib import Path
p=Path(__file__).parent
app=Path('app/src/mass_properties/about.rs').read_text()
s="""//! The flat Loft's Pair and Trio have one hand figure on both routes (N-725).
use solid_engine::Mesh;
use std::f64::consts::PI;

// Integrate the round stock before the side Chamfer. Clip the through-hole
// disk by the upper wall and the bottom round. Use arc angle to avoid the
// singular slope at y = 0.
fn filleted_stock(hole: Option<[f64; 2]>) -> [f64; 9] {
"""+app[app.index('    let (a, b) = (7_f64',app.index('fn flat_pair_trio_picked')):app.index('    let sin_as = if side_bevel')]+app[app.index('    let y_exit ='):app.index('    for (p0, p1)')]+"""
    let dp = phi_max / n as f64;
    for i in 0..=n {
        let phi = i as f64 * dp;
        let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (dp / 3.);
        let y = yc - r * phi.cos();
        let dy = r * phi.sin();
        let zf = zc + r * phi.sin();
        let (x, z) = (8. + a * y, 4. + b * y);
        let rect = 2. * x * (zf + z);
        let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(zf);
        let area = rect - a_h;
        v += wt * area * dy;
        mx -= wt * ix_h * dy;
        my += wt * y * area * dy;
        mz += wt * (rect * 0.5 * (zf - z) - iz_h) * dy;
        a_lat += wt * ((2. * (zf + z) * u + 2. * x * w + arc_h) * dy + (2. * x - chord_h) * r);
    }
    for (y0, y1) in [(y_tan, y_exit), (y_exit, 40.)] {
        let h = (y1 - y0) / n as f64;
        for i in 0..=n {
            let y = y0 + i as f64 * h;
            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (h / 3.);
            let (x, z) = (8. + a * y, 4. + b * y);
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(z);
            let area = 4. * x * z - a_h;
            v += wt * area;
            mx -= wt * ix_h;
            my += wt * y * area;
            mz -= wt * iz_h;
            a_lat += wt * (4. * z * u + (4. * x - chord_h) * w + arc_h);
        }
    }
    let area = a_lat + 16. * (zc + 4.) - disk(zc).0 + 450. - disk(7.5).0;
    [30., 40., 15., v, v / 1000., area, mx / v, my / v, mz / v]
}

"""+app[app.index('type V3 ='):app.index('// Exact integration of a quadratic')]
s=s.replace('/// [`flat_pair_trio_picked_edge_only_hand`] without its bevel.','/// [`filleted_stock`] before the bevel.').replace('flat_pair_trio_picked_edge_only_hand(hole, 1., false)','filleted_stock(hole)')
for name in ['flat_run_removed','flat_pair_trio_whole_run_hand','assert_run_cut']:
 s=s.replace('fn '+name+'(', 'pub(super) fn '+name+'(')
s=s.replace('/// Every edge of', '''/// On both the kernel stock and the plain triangle stock, the bottom
/// face ends one Size in from x = 8k. The old side-only cut ended at 8k.
/// Every edge of''').replace('    let size = k;', '''    let bottom = m.positions.iter().filter(|p| (p[1] as f64).abs() <= 1e-3 * k)
        .map(|p| p[0] as f64).fold(f64::NEG_INFINITY, f64::max);
    assert!((bottom - 7. * k).abs() <= 1e-3 * k, "{name}: bottom reaches x = {bottom}, expected {}", 7. * k);
    let size = k;''')
s+="""
// The rounded digits alone can hide a missed piece.
pub(super) fn assert_measures(name: &str, m: &Mesh, miss:f64, truth: [f64;9]) {
    for (figure, shown, hand) in [("volume",m.shown_volume(miss),truth[3]),("area",m.shown_area(miss),truth[5])] {
        assert!((shown.value-hand).abs()<=shown.error,"{name} {figure}: {shown:?} for {hand}");
    }
}
"""
(p/'whole_run.rs').write_text(s)
