
    #[test]
    fn bd_walk() {
        let zero = [0.;3];
        let edge = |id,points| BrepEntity{id,kind:"line",size:1.,at:zero,normal:None,convex:true,smooth:false,radius:None,names:vec![],faces:vec![0,1],points};
        let rim=edge(28,vec![zero,[1.,1.,0.],[2.,0.,0.],[1.,-1.,0.],zero]);
        let closed=along(&[rim],0,&[28]);
        eprintln!("BD rim {closed:?}");
        assert_eq!(closed,[(0,0)]);
        let mut e:Vec<_>=(0..5).map(|n|edge(n+10,vec![[n as f64,0.,0.],[(n+1) as f64,0.,0.]])).collect();
        let ids=[10,11,12,13,14,15,16,17];
        let middle=along(&e,2,&ids);
        eprintln!("BD middle {middle:?}");
        assert_eq!(middle,[(2,0),(1,1),(3,1),(0,2),(4,2)]);
        e.push(edge(15,vec![[2.,0.0000009,0.],[2.,1.,0.]]));
        e.push(edge(16,vec![[2.,1.,0.],[2.,2.,0.]]));
        e.push(edge(17,vec![[2.,2.,0.],[4.,0.,0.]]));
        let branch=along(&e,2,&ids);
        eprintln!("BD branch and loop {branch:?}");
        assert_eq!(branch,[(2,0),(1,1),(3,1),(5,1),(0,2),(4,2),(6,2),(7,2)]);
    }
    #[test]
    fn bd_bosses() {
        std::thread::Builder::new().stack_size(stack_size()).spawn(||{
            guarded(stack_size(), &CancelToken::new(), None, || {
                for delta in [2e-9,5e-10]{
                    let mut k=new_kernel();
                    let (mut b,rims)=two_bosses(&mut k,[1.+delta,1.])?;
                    for order in [[0,1],[1,0]]{
                        let picks: Vec<Pick>=order.iter().map(|&n|Pick{edge:rims[n],run:vec![(rims[n],0)]}).collect();
                        let found=strips(&k,&mut b,&rims,Some(&picks),2.,false)?;
                        eprintln!("BD delta={delta:e} order={order:?} rims={rims:?} actual={:.17?}",found.iter().map(|s|(s.edge,s.width,s.need,s.order)).collect::<Vec<_>>());
                        let winner=named(found).unwrap().edge;
                        eprintln!("BD winner {winner}");
                        assert_eq!(winner,rims[if delta>1e-9{1}else{order[0]}]);
                    }
                }
                Ok(())
            }).unwrap()
        }).unwrap().join().unwrap();
    }
