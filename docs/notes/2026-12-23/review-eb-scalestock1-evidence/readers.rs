mod example { 
use solid_engine::*;

pub fn stock(base: f64, wall: f64) -> Solid {
    let corners = [[60., 0.], [60., base], [6., base], [6., wall], [0., wall]];
    Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: corners.into_iter().map(|to| Segment::Line { to }).collect(),
            }],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    }
}

pub fn rib(stock: Solid, points: &[P2], flipped: bool) -> Solid {
    Solid::Rib {
        solid: Box::new(stock),
        path: Box::new(SweepPath {
            frame: SketchFrame {
                plane: Plane::Xy,
                position: [0., 0., 30.],
                rotation: [0.; 3],
            },
            start: points[0],
            segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
            closed: false,
        }),
        thickness: 6.,
        flipped,
        include_stock: true,
    }
}
pub fn rounded_corner(radius: f64) -> Solid {
    Solid::Fillet { solid: Box::new(stock(6.,60.)), radius, edges: vec![[6.,6.,0.]] }
}
}
#[test]fn readers(){
let base=bx([40.,20.,30.]);let shell=|s,open|Solid::Shell{solid:Box::new(s),thickness:2.,open};
let hole=Solid::Hole{solid:base.clone().into(),at:FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]},diameter:6.,depth:Some(10.),shape:Default::default()};
let top=FacePick{point:[10.,10.,0.],normal:[0.,1.,0.]};
let cylinder=Solid::Cylinder{radius:10.,top_radius:10.,height:20.};
for(name,s)in [("box",shell(base,vec![top])),("through",shell(cylinder,vec![])),("sampled",shell(hole,vec![])),("rib",example::rib(example::stock(6.,60.),&[[6.,36.],[36.,6.]],false)),("ribblank",example::rib(example::rounded_corner(5.),&[[6.,36.],[36.,6.]],false))]{
for rt in ["mesh","exact"]{
let msg=match if rt=="mesh"{mesh(&s)}else{exact(&s)}{Ok(m)=>figures(&m,0.),Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{name}-{rt}\t{msg}");
}}}
