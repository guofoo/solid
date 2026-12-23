from pathlib import Path
d=Path('vendor/csg_brep_model/src')
p=d/'ops.rs'
s=p.read_text()
s=s.replace('    let weld = weld::measure(','''    let _timer = ChamferTiming("weld",crate::cost::thread_cpu());
    let weld = weld::measure(''')
s+='''
pub(crate) struct ChamferTiming(pub &'static str,pub u64);
impl Drop for ChamferTiming {
    fn drop(&mut self) {
        let ns=crate::cost::thread_cpu().saturating_sub(self.1);
        eprintln!("THREAD_NS {} {}",self.0,ns);
    }
}
'''
p.write_text(s)
p=d/'engine.rs'
s=p.read_text()
i='            let stage = crate::cost::stage(step_stage(&step.op));'
assert s.count(i)==1
p.write_text(s.replace(i,'''            let _time = matches!(step.op, BrepOp::Chamfer {..}).then(|| ops::ChamferTiming("chamfer",crate::cost::thread_cpu()));
'''+i))
