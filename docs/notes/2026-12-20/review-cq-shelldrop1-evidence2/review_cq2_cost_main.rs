use solid_engine::*;
use solid_model::{Document,Kind};
#[path="/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm/crates/engine/tests/support/display.rs"] mod display;
pub(crate) fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if below_half_thousandth(v) { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

// The original three-decimal tolerance is also used for construction
// decisions (N-181) and copy names. A finer label must not move a point.
pub(crate) fn below_half_thousandth(v: f64) -> bool { v.abs() < 0.0005 }
pub(crate) fn measure_text(measure: solid_engine::Bounded, span: Option<f64>) -> Option<String> {
    measure.readable(span).map(show_number)
}

#[derive(Clone)]
pub(super) struct BodyMeasures {
    pub(super) exact: bool,
    pub(super) hole_counts: Vec<solid_engine::HoleCount>,
    pub(super) finish_runs: Vec<solid_engine::FinishRun>,
    pub(super) combination: Option<solid_engine::CombinationReport>,
    /// Hole entries left out of this body's history because they have nothing to cut.
    pub(super) left_out: Vec<solid_engine::LeftOutCopy>,
    /// Stored edges of this body's rows found with an end they were picked at no longer at
    /// them (N-162).
    pub(super) unheld_ends: Vec<solid_engine::UnheldEnd>,
    pub(super) reason: Option<String>,
    size: [solid_engine::Bounded; 3],
    /// The volume, area and centre the window writes, each with how far it can be off (N-088):
    /// all from one body, the engine's `Mesh::shown_*` (the one place that decides the digits).
    pub(super) volume: solid_engine::Bounded,
    area: solid_engine::Bounded,
    centre: (P3, f64),
    // A cached nested measure may be turned after evaluation.
    approximate: Option<std::sync::Arc<Mesh>>,
}

impl BodyMeasures {
    /// The measures of `mesh`, a body built from sketches that miss their own dimensions by up
    /// to `sketch_miss` mm (`Document::sketch_miss`).
    pub(super) fn from_mesh(mesh: &std::sync::Arc<Mesh>, sketch_miss: f64) -> Self {
        Self {
            exact: mesh.exact, hole_counts: mesh.hole_counts.clone(), finish_runs: mesh.finish_runs.clone(), combination: mesh.combination, left_out: mesh.left_out.clone(),
            unheld_ends: mesh.unheld_ends.clone(),
            reason: mesh.approximation_reason().map(str::to_owned),
            size: mesh.shown_size(sketch_miss),
            volume: mesh.shown_volume(sketch_miss),
            area: mesh.shown_area(sketch_miss),
            centre: mesh.shown_centre(sketch_miss),
            approximate: (!mesh.exact).then(|| mesh.clone()),
        }
    }

    // If the error bound leaves no significant digit, neither a zero
    // volume nor a mass or centre derived from it describes the solid.
    fn has_volume(&self) -> bool {
        self.volume.readable(None).is_some()
    }

    pub(super) fn size_and_volume(&self) -> String {
        let [x, y, z] = self.size.map(|side| measure_text(side, None).unwrap_or_else(|| "—".into()));
        let prefix = if self.exact { "" } else { "about " };
        let volume = match measure_text(self.volume, None) {
            Some(value) if self.exact => format!("volume {value} mm3"),
            Some(value) => format!("about {value} mm3"),
            None => "volume unavailable".into(),
        };
        format!("{prefix}{x} x {y} x {z} mm, {volume}")
    }

    fn has_area(&self) -> bool {
        self.area.readable(None).is_some()
    }

}
fn midspan_y_hits(m: &Mesh, x0: f64, z0: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for (_, tri) in m.face_triangles() {
        let [a, b, c] = tri;
        let (ax, az) = (a[0] - x0, a[2] - z0);
        let (bx, bz) = (b[0] - x0, b[2] - z0);
        let (cx, cz) = (c[0] - x0, c[2] - z0);
        let d0 = ax * bz - az * bx;
        let d1 = bx * cz - bz * cx;
        let d2 = cx * az - cz * ax;
        let denom = d0 + d1 + d2;
        if denom.abs() < 1e-18 {
            continue;
        }
        let s = denom.signum();
        if d0 * s >= -1e-12 * denom.abs()
            && d1 * s >= -1e-12 * denom.abs()
            && d2 * s >= -1e-12 * denom.abs()
        {
            let y = (d1 * a[1] + d2 * b[1] + d0 * c[1]) / denom;
            if y.is_finite() {
                ys.push(y);
            }
        }
    }
    ys.sort_by(|a, b| a.total_cmp(b));
    let mut dedup: Vec<f64> = Vec::new();
    for y in ys {
        if dedup.last().is_none_or(|&prev| (y - prev).abs() > 1e-6) {
            dedup.push(y);
        }
    }
    dedup
}
#[test]
fn tracked() {
 let mut count=0;
 for f in include_str!("parts").lines() {
    let doc=Document::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(f).as_path()).unwrap();
    for it in doc.items().iter().filter(|it|matches!(it.kind,Kind::Shell{..})){
        if it.suppressed {continue;} count+=1;
        if count>50{return;} eprintln!("PART\t{f}\t{}",it.id);
        let m=display::final_mesh(doc.tagged_solid_of(it.id).unwrap());
        let x=BodyMeasures::from_mesh(&m,doc.sketch_miss(it.id));
        eprintln!("ROW\t{f}\t{}\t{}\t{}\t{:.15}\t{:.15}\t{}\t{:?}\t{:?}",it.id,it.suppressed,m.exact,m.volume,m.area,x.size_and_volume(),measure_text(x.area,None),m.approximation_reason());
    }
 }
 eprintln!("TOTAL\t{count}");
}
fn outline(w:f64,h:f64,d:f64,t:f64,s:f64,n:usize)->Solid{
 let shape=Outline::Path{start:[0.,0.],segments:vec![Segment::Line{to:[w,0.]},Segment::Line{to:[w,h]},Segment::Arc{through:[w/2.,h+s],to:[0.,h]}]};
 let stock=Solid::Extrude{profile:Profile{outlines:vec![shape]},plane:Plane::Xy,height:d,both:false};
 let open=vec![FacePick{point:[w/4.,h/4.,d],normal:[0.,0.,1.]},FacePick{point:[w/4.,h/4.,0.],normal:[0.,0.,-1.]},FacePick{point:[w,h/4.,d/2.],normal:[1.,0.,0.]}];
 Solid::Shell{solid:Box::new(stock),thickness:t,open:open[..n].to_vec()}
}
#[test]
fn matrix(){
 let more=std::env::var_os("EXTRA").is_some();
 for (w,h,d,t,start) in [(5.,5.,5.,0.5,1e-5),(20.,10.,10.,1.,1e-5),(40.,20.,10.,2.,1e-5),(200.,100.,50.,5.,1e-4)]{
 let bows=if more{vec![1e-6,2e-6,3e-6,4e-6,5e-6,7e-6,9e-6,1.1e-5,1.5e-5,2e-5,3e-5,5e-5,7e-5]}else{vec![start,start*10.,start*100.]};
 for mag in bows{
 for s in [mag,-mag]{
 for n in 1..=3{
   eprintln!("CELL\t{w}\t{s:.2e}\t{n}");
   let m=display::final_mesh(outline(w,h,d,t,s,n));
   let hits=midspan_y_hits(&m,w/2.,d/2.);
   let v=m.shown_volume(0.);
   let shown=measure_text(v,None).unwrap();
   eprintln!("BUILD\t{w}\t{h}\t{d}\t{t}\t{s:.2e}\t{n}\t{}\t{:.12}\t{}\t{}\t{:.12}\t{}\t{:?}",m.exact,m.volume,shown,shown_step(v.error),hits[hits.len()-2],BodyMeasures::from_mesh(&m,0.).size_and_volume(),m.approximation_reason());
 }
 }
 }
 }
}
