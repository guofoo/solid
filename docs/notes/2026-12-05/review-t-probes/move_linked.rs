use solid_model::Document;
use solid_engine::Curve;
use std::path::PathBuf;
#[test]fn moving_the_original_after_trimming_either_member(){
    let o=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());
    for kind in ["mirror","row","ring","offset"]{for what in ["source","copy"]{
        let name=format!("{kind}-{what}");let mut d=Document::open(&o.join(format!("side/{name}-after.solid"))).unwrap();
        let result=d.sketch_move_point(1,1,[20.,5.]);eprintln!("drag {name} {result:?}");if result.is_err(){continue}
        let g=d.sketch_geometry(1).unwrap();let centres=g.curves.iter().filter_map(|c|match c.1{Curve::Arc{center,..}|Curve::Circle{center,..}=>g.points.iter().find(|p|p.0==center).map(|p|p.1),_=>None}).collect::<Vec<_>>();
        let [x,y]=centres[0];let mut max=0f64;
        for (i,xy) in centres.iter().enumerate().skip(1){
            let ideal=match kind{"mirror"=>[-x,y],"row"=>[x+20.*i as f64,y],"ring"=>{let (si,co)=(std::f64::consts::TAU*i as f64/3.).sin_cos();[x*co-y*si,x*si+y*co]},_=>[x,y]};
            max=max.max((xy[0]-ideal[0]).hypot(xy[1]-ideal[1]));
        }
        eprintln!("CHECK {name} {:?} placement error {max:.12} freedoms {:?}",centres,d.sketch_state(1).map(|s|(s.freedom,s.redundant.clone())));
    }}
}

