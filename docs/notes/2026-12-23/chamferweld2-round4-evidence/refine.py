from pathlib import Path
src=Path('vendor/csg_brep_model/src')
p=src/'ops/weld.rs';t=p.read_text()
t=t.replace('''                self.distance = d;
                if let Ok(area)''','''                self.distance = d;
                if let Ok(strips) = edge_strips(k, body, d) {
                    self.area += strips;
                }
                if let Ok(area)''')
i=t.index('    let mut area = 0.;',t.index('pub(super) fn measure'))
j=t.index('    Ok(ChamferWeld',i)
block=t[i:j]
t=t[:i]+'    let area = edge_strips(k, stock, distance)?;\n'+t[j:]
i=t.index('pub(super) fn measure')
t=t[:i]+'''fn edge_strips(k: &Kernel, stock: &Body, distance: f64) -> Result<f64, BrepError> {
'''+block+'''    Ok(area)
}

'''+t[i:]
p.write_text(t)
p=src/'engine.rs'
t=p.read_text().replace('''            } else if chamfered && matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union } | BrepOp::Mirror { keep: true, .. }) {''','''            } else if chamfered && self.chamfer_weld.local.is_none()
                && matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union } | BrepOp::Mirror { keep: true, .. })
            {''')
p.write_text(t)
p=src/'engine/weld_motion.rs'
t=p.read_text()+'''
#[test]
fn scale_keeps_the_skin_when_the_footprint_has_a_hole() {
    let engine = Engine::default();
    let mut steps = stock();
    let BrepOp::Extrude { sketch, .. } = &mut steps[0].op else { unreachable!() };
    sketch.shapes.push(Shape::Circle { center:[4.,3.5], r:0.5 });
    let initial = engine.display_properties(steps.clone(), &|| false).unwrap();
    assert!(initial.chamfer_weld.local.is_none());
    steps.push(BrepStep{
        key:[3;32],
        op:BrepOp::Place { at:[0.;3],rotate:[0.;3],scale:[2.;3] },
        inputs:vec![[2;32]],
    });
    let weld=engine.display_properties(steps,&||false).unwrap().chamfer_weld;
    let p=weld.local.unwrap();
    assert!(p.needs_skin);
    assert_eq!(weld.volume,8.*initial.chamfer_weld.volume);
    assert_eq!(weld.area,4.*initial.chamfer_weld.area);
    assert_eq!(weld.distance,2.*initial.chamfer_weld.distance);
    assert!((p.volume-8.*initial.volume).abs()<=weld.volume);
}
'''
p.write_text(t)
base=Path('crates/model/tests/chamfer_weld')
p=base/'motion.rs';t=p.read_text()
i=t.index('#[test]\nfn intersections()');j=t.index('mod tangencies;',i)
(base/'motion/intersections.rs').write_text('//! Mouths shared by mirrored and overlapping prisms.\nuse super::*;\n\n'+t[i:j])
t=t[:i]+'mod intersections;\n'+t[j:]
t=t.replace('    count: usize,','    count: usize,\n    print_table: bool,').replace('            count: 0,','''            count: 0,
            // With --nocapture, emit one tab-separated record per reading.
            print_table: std::env::args_os().any(|arg| arg == "--nocapture"),''')
t=t.replace('                    eprintln!("ROW\\t{key}\\tfailed\\t{}", e.message);\n','')
i=t.index('            eprintln!(')
j=t.index('            if let Some(before)',i)
t=t[:i]+'            if self.print_table {\n'+t[i:j]+'            }\n'+t[j:]
p.write_text(t)
