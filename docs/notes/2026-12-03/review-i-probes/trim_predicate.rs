type P3=[f64;3];
mod display {type V=super::P3;
pub(crate) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
}
fn along([a, b]: [P3; 2], chord: [P3; 2], tol: f64) -> bool {
    use crate::display::{dot, sub};
    let axis = sub(b, a);
    let length2 = dot(axis, axis);
    if length2 <= tol * tol {
        return false;
    }
    chord.iter().all(|&p| {
        let d = sub(p, a);
        let t = dot(d, axis) / length2;
        let off: P3 = std::array::from_fn(|i| d[i] - t * axis[i]);
        let slack = tol / length2.sqrt();
        (-slack..=1. + slack).contains(&t) && dot(off, off) <= tol * tol
    })
}
pub(crate) fn is_straight(points: &[P3]) -> bool {
    use crate::display::{dot, sub};
    let (Some(&origin), Some(&end)) = (points.first(), points.last()) else { return false };
    let delta = sub(end, origin);
    let length = dot(delta, delta).sqrt();
    if length <= 1e-12 { return false; }
    let direction = delta.map(|x| x / length);
    points.iter().all(|&point| {
        let offset = sub(point, origin);
        let along = dot(offset, direction);
        let remainder = std::array::from_fn(|i| offset[i] - along * direction[i]);
        dot(remainder, remainder) < 1e-16 * length * length
    })
}
fn main(){
    let t=1e-8;let line=[[0.,0.,0.],[10.,0.,0.]];
    for (name,p,want) in [("end inside slack",[10.+0.8*t,0.,0.],true),("end outside slack",[10.+1.2*t,0.,0.],false),("diagonal corner",[10.+0.8*t,0.8*t,0.],true),("beside",[10.,1.2*t,0.],false)]{
        let v=along(line,[[9.,0.,0.],p],t);println!("{name}: {v}, end distance {}",(p[0]-10.).hypot(p[1]));assert_eq!(v,want);
    }
    for gap in [1e-3,4.*t,0.5*t]{
        let edge1=[[0.,0.,0.],[1.,0.,0.]];let edge2=[[1.+gap,0.,0.],[2.,0.,0.]];
        for chord in [[[0.5,0.,0.],[1.5,0.,0.]],[[1.,0.,0.],[1.+gap,0.,0.]]]{
            println!("gap {gap} chord {chord:?}: {}",[edge1,edge2].into_iter().any(|edge|along(edge,chord,t)));
        }
    }
    for len in [10.,1_000_000.]{
        for bow in [0.0001,0.005,0.02]{
            println!("line kind length {len} mid bow {bow} straight {}",is_straight(&[[0.,0.,0.],[len/2.,bow,0.],[len,0.,0.]]));
        }
    }
}
