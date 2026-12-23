from pathlib import Path
import os
w=Path(os.environ['W'])
t=(Path(os.environ['E'])/'probes/dw_scale_probe.rs').read_text().replace('/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables',str(w))
i=t.index('    for (name, pts)')
j=t.index('        let k_ex',i)
t=t[:i]+'''    for (name, pts) in [("trap_notch", &trap), ("two_notches", &two_n), ("step_in_side", &step)] {
        for skin in [false,true]{
        let mut shapes=vec![Shape::Polygon {points:pts.clone(),fillet:0.}];
        if skin {shapes.push(Shape::Circle{center:[3.,3.5],r:0.5});}
        let sk=Sketch::new(shapes);
'''+t[j:]
i=t.index('        let (hv0, ha0, hc0)')
j=t.index('        let (hv, ha, hc)',i)
t=t[:i]+'''        let (mut hv0, mut ha0, mut hc0) = hand_prism_bottom_chamfer(pts, 20.0, s);
        let name=format!("{name}-skin{skin}");
        if skin{
        let dv=5.*std::f64::consts::PI;
        hc0=std::array::from_fn(|i|(hc0[i]*hv0-[3.,3.5,10.][i]*dv)/(hv0-dv));
        hv0-=dv;ha0+=19.5*std::f64::consts::PI;
        }
'''+t[j:]
t=t.replace('let v_err = pw.volume.max(area * pw.distance);','let p=pw.local.unwrap();let v_err=(props.volume-p.volume).abs()+p.volume_rounding+if p.needs_skin{pw.volume.max(area*pw.distance)}else{0.};').replace('let a_err = pw.area;', 'let a_err=(area-p.area).abs().max(p.face_bound)+p.area_rounding+area*1e-9+if p.needs_skin{pw.area}else{0.};').replace('let c_err = 2.0 * v_err * diag / props.volume.abs();','let c_err=(0..3).map(|i|props.centre[i]-p.moment[i]/p.volume).fold(0.,f64::hypot)+2.*diag*(p.volume_rounding+if p.needs_skin{pw.volume}else{0.})/p.volume;')
t=t.replace('let props = engine.display_properties(vec![ex_step, ch_step, pl_step],','let props = engine.display_properties(vec![ex_step.clone(), ch_step.clone(), pl_step],')
i=t.index('        assert!(pw.local.is_none()')
t=t[:i]+'''        assert_eq!(p.needs_skin,skin);
        let bad=BrepStep{key:key(nk),op:BrepOp::Place{at:[0.;3],rotate:[0.;3],scale:[2.,1.,1.]},inputs:vec![k_ch]};nk+=1;
        let answer=engine.display_properties(vec![ex_step,ch_step,bad],&stop);
        assert!(answer.is_err());
        writeln!(f,"{name}\\t2x1x1\\t{local_before}\\trefused").unwrap();
    }}
}
'''
(w/'scale.rs').write_text(t)
