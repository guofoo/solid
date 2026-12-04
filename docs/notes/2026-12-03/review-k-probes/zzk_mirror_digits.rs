//! Review K: written digits of mirrored round bodies and other bodies against closed forms.
use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{Document, Plane3, Shape, ShapeKind};
use std::f64::consts::PI;
fn written(label: &str, d: &Document, id: u64, truth: f64) {
    let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
    let shown = m.shown_volume(d.sketch_miss(id));
    let step = solid_engine::shown_step(shown.error);
    let w = (shown.value / step).round() * step;
    let t = (truth / step).round() * step;
    let bears = (2. * (m.volume - truth).abs()).max(1e-3);
    let bears_step = 10f64.powf(bears.log10().ceil()).max(1e-3);
    println!("DIGITS {label}: truth {truth:.6} built {:.6} exact {} shown {:.6} +- {:.2e}; step {step}; writes {w:.4} truth rounds to {t:.4} {}; coarser than it bears by {:.0} places",
        m.volume, m.exact, shown.value, shown.error, if (w - t).abs() > step / 2. { "UNTRUE DIGIT" } else { "true" }, (step / bears_step).log10());
}
#[test]
fn zzk_mirror_digits() {
    for (r, h, x) in [(10., 20., 30.), (8.571, 37.891, 25.), (12.5, 3.3, 40.)] {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: h });
        d.set_position(c, [x, 0., 0.]);
        let m = d.mirror_with_mode(c, Plane3::Yz, 0., true, true).unwrap();
        written(&format!("mirror of cylinder r {r} h {h}"), &d, m, 2. * PI * r * r * h);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [x, 0.], radius: r }).unwrap();
        let e = d.extrude(s, -h).unwrap();
        written(&format!("circle r {r} extruded down {h}"), &d, e, PI * r * r * h);
        let m = d.mirror_with_mode(e, Plane3::Yz, 0., true, true).unwrap();
        written(&format!("its mirror"), &d, m, 2. * PI * r * r * h);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Path { start: [x, -r], segments: vec![Segment::Arc { through: [x + r, 0.], to: [x, r] }] }).unwrap();
        let e = d.extrude(s, -h).unwrap();
        written(&format!("half disc r {r} down {h}"), &d, e, PI * r * r * h / 2.);
        let sp = d.add(ShapeKind::Sphere);
        d.set_shape(sp, Shape::Sphere { radius: r });
        d.set_position(sp, [0., 100., 0.]);
        let ms = d.mirror_with_mode(sp, Plane3::Xz, 0., true, true).unwrap();
        written(&format!("mirror of sphere r {r}"), &d, ms, 2. * 4. / 3. * PI * r * r * r);
    }
}
