
#[test]
fn the_move_along_the_trim() {
    use crate::{guarded, new_kernel, profile::Frame, query, stack_size, CancelToken};
    use makepad_csg_cad::{Shape, Sketch};
    let check = || -> Result<(), BrepError> {
        let mut k = new_kernel();
        let frame = Frame {origin: [0.;3], u:[1.,0.,0.], v:[0.,1.,0.]};
        let mut missed = vec![];
        for degrees in [15_f64,30.,60.] {
            let a = degrees.to_radians();
            let sk = Sketch::new(vec![Shape::Polygon {
                points: vec![[0.,0.],[30.,0.],[30.,6.],[2./a.tan(),2.]],
                fillet: 0.,
            }]);
            for gap in [1e-5,3e-5,4.5e-5] {
                let mut b = super::extrude(&mut k,&sk,&frame,[0.,0.,1.],20.)?;
                let picked = query::edges(&k,&mut b)?.into_iter().find(|e| e.mid == [15.,0.,0.]).unwrap().id;
                let (_, weld) = super::chamfer_with_weld(&mut k,&mut b,&[picked],2.-gap)?;
                // Intersection of y = Size with y = x tan(a).
                let slide = gap/a.sin();
                if weld.distance < slide - 1e-10 {
                    missed.push((degrees, gap, slide, weld.distance));
                }
            }
        }
        assert!(missed.is_empty(), "angle, gap, slide, measured: {missed:?}");
        Ok(())
    };
    std::thread::Builder::new().stack_size(stack_size())
        .spawn(move || guarded(stack_size(), &CancelToken::new(), None, check).unwrap())
        .unwrap().join().unwrap();
}
