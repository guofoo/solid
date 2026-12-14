
    // An edge cut in two. Supply both pieces to strips while one is in the pick's run.
    // The other must fall through (a) and (b) and inherit its curve's index via (c).
    #[test]
    fn bd_split_curve_fallback() {
        std::thread::Builder::new().stack_size(stack_size()).spawn(||{
            guarded(stack_size(), &CancelToken::new(), None, || {
                let mut k = new_kernel();
                let stock = ops::make_box(&mut k,[80.,15.,50.])?;
                let mut slot = ops::make_box(&mut k,[10.,20.,20.])?;
                ops::place(&mut k,&mut slot,[0.,0.,-25.],[0.;3])?;
                let mut b = ops::boolean(&mut k,BoolMode::Difference,stock,slot)?;
                for (x,z) in [(-20.,-15.),(20.,-16.),(0.,16.)] {
                    let mut drill = ops::make_cylinder(&mut k,4.,20.)?;
                    ops::place(&mut k,&mut drill,[x,0.,z],[0.;3])?;
                    b = ops::boolean(&mut k,BoolMode::Difference,b,drill)?;
                }
                let edges = query::edges(&k,&mut b)?;
                let locate = |x,z| edges.iter().position(|e|len(sub(e.mid,[x,7.5,z]))<1e-7).unwrap();
                let (left,right,back)=(locate(-22.5,-25.),locate(22.5,-25.),locate(0.,25.));
                eprintln!("BD split left={left} right={right} back={back}");
                for later_first in [false,true] {
                    let make=|edge|Pick{edge,run:vec![(edge,0)]};
                    let mut picks=[make(left),make(back)];
                    if later_first { picks.reverse(); }
                    let found=strips(&k,&mut b,&[left,back,right],Some(&picks),7.,false)?;
                    let slot=usize::from(later_first);
                    for (edge,expected,gap) in [(left,slot,6.),(right,slot,5.),(back,1-slot,5.)]{
                        let s=found.iter().find(|s|s.edge==edge).expect("strip");
                        eprintln!("BD split edge={edge} order={:?} picked={} width={:.17} need={:.17}",s.order,s.beside_picked,s.width,s.need);
                        assert!(s.beside_picked && (s.width-gap).abs()<MEASURE);
                        assert_eq!(s.order,(expected,0));
                    }
                    let winner=named(found).unwrap().edge;
                    eprintln!("BD split winner {winner}");
                    assert_eq!(winner,if later_first{back}else{right});
                }
                Ok(())
            }).unwrap()
        }).unwrap().join().unwrap();
    }
