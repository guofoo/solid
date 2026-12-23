//! The trim fitted at the cross bore has its own error even though
//! the straight chamfer does not reach the boss (review DW).
use super::*;
use solid_model::{Shape, ShapeKind};
#[test]
fn fitted_trim_and_weld_add() {
    let mut misses = vec![];
    let place = TempPlace::new("weld-trim");
    let gaps_ft = [-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5];
    for &gap in &gaps_ft {
        let s = 2.0 + gap;
        // A half-round boss. Integrate the bore by slicing both
        // cylinders at y=14.5+2 cos(theta) with Simpson weights.
        {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 12.] },
                        Segment::Line { to: [25., 12.] },
                        Segment::Arc {
                            through: [20., 17.],
                            to: [15., 12.],
                        },
                        Segment::Line { to: [11., 12.] },
                        Segment::Line { to: [7., 2.] },
                        Segment::Line { to: [3., 12.] },
                        Segment::Line { to: [0., 12.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let cyl = d.add(ShapeKind::Cylinder);
            d.set_shape(
                cyl,
                Shape::Cylinder {
                    radius: 2.0,
                    height: 14.0,
                },
            );
            d.set_rotation(cyl, [0.0, 0.0, 90.0]);
            d.set_position(cyl, [20.0, 14.5, 10.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, cyl]).unwrap();
            if gap == -4.5e-5 {
                let stock=built(&d.tagged_solid_of(stock_id).unwrap()).unwrap();
                assert!(stock.exact);
                eprintln!("STOCK\t{}\t{}",stock.volume,stock.shown_volume(0.).error);
            }
            let ch = super::contact::bevel(&mut d, stock_id, s, true);

            let mut bore_v = 0.0;
            let mut bore_my = 0.0;
            let mut bore_wall_a = 0.0;
            let mut boss_cut_a = 0.0;
            let n_int = 4096;
            for i in 0..=n_int {
                let th = PI * (i as f64) / (n_int as f64);
                let w_s = (PI / (3.0 * n_int as f64))
                    * if i == 0 || i == n_int {
                        1.0
                    } else if i % 2 == 0 {
                        2.0
                    } else {
                        4.0
                    };
                let y = 14.5 + 2.0 * th.cos();
                let z_half = 2.0 * th.sin();
                let dy_abs = 2.0 * th.sin() * w_s;
                let x_half = (25.0 - (y - 12.0).powi(2)).sqrt();
                let dv = 4.0 * z_half * x_half * dy_abs;
                bore_v += dv;
                bore_my += dv * y;
                bore_wall_a += 4.0 * x_half * (2.0 * w_s);
                boss_cut_a += 2.0 * (2.0 * z_half) * (5.0 / x_half) * dy_abs;
            }
            let poly = vec![
                [0., 0.],
                [30., 0.],
                [30., 12.],
                [11., 12.],
                [7., 2.],
                [3., 12.],
                [0., 12.],
            ];
            let h_poly = contact::wedge(&poly, s);
            let semi_a = 0.5 * PI * 25.0;
            let semi_v = semi_a * 20.0;
            let semi_cy = 12.0 + 20.0 / (3.0 * PI);
            let v_with_boss = h_poly.v + semi_v;
            let a_with_boss = h_poly.a + 2.0 * semi_a + (PI * 5.0 - 10.0) * 20.0;
            let c_with_boss = [
                (h_poly.v * h_poly.c[0] + semi_v * 20.0) / v_with_boss,
                (h_poly.v * h_poly.c[1] + semi_v * semi_cy) / v_with_boss,
                (h_poly.v * h_poly.c[2] + semi_v * 10.0) / v_with_boss,
            ];
            let v = v_with_boss - bore_v;
            let a = a_with_boss - boss_cut_a + bore_wall_a;
            let c = [
                (v_with_boss * c_with_boss[0] - bore_v * 20.0) / v,
                (v_with_boss * c_with_boss[1] - bore_my) / v,
                (v_with_boss * c_with_boss[2] - bore_v * 10.0) / v,
            ];

            for pass in ["built", "open"] {
                if pass == "open" {
                    let path = place.join("trim.solid");
                    d.save(&path).unwrap();
                    d = Document::open(&path).unwrap();
                }
                let mesh = built(&d.tagged_solid_of(ch).unwrap()).unwrap();

                let miss=d.sketch_miss(ch);
                eprintln!("BARE\t{gap}\t{pass}\t{}\t{}\t{}\t{}\t{}\t{miss}",mesh.volume,mesh.area,mesh.centre[0],mesh.centre[1],mesh.centre[2]);
                let vol = mesh.shown_volume(miss);
                let area = mesh.shown_area(miss);
                let (p, dc) = mesh.shown_centre(miss);
                let route=if mesh.exact {"exact"}else{"triangles"};
                for (key,x,hand,doubt) in [("V",vol.value,v,vol.error),("A",area.value,a,area.error),("X",p[0],c[0],dc),("Y",p[1],c[1],dc),("Z",p[2],c[2],dc)]{
                   let step=solid_engine::shown_step(doubt);
                   let shown=solid_engine::Bounded{value:x,error:doubt}.shown();
                   eprintln!("READING\t{gap}\t{pass}\t{route}\t{key}\t{x}\t{hand}\t{doubt}\t{shown}\t{step}\t{}\t{}\t{:?}",(x-hand).abs()<=doubt,(shown-hand).abs()<=step,mesh.approximation_reason());
                }
                if (vol.value - v).abs() > vol.error
                    || (area.value - a).abs() > area.error
                    || (0..3).any(|i| (p[i] - c[i]).abs() > dc)
                {
                    misses.push(format!("{gap} {pass} dV {} +/- {}", (vol.value - v).abs(), vol.error));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:?}");
}
