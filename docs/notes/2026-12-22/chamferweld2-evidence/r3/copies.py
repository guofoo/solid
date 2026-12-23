from pathlib import Path
d=Path('vendor/csg_brep_model/src')
p=d/'engine.rs'
s=p.read_text()
i=s.index('    fn evict(')
i=s.rfind('\n\n',0,i)+2
s=s[:i]+'''    // Integrals add for separated copies. A further cut can remove
    // just one of two compensating changes, so keep the unsigned skin
    // bound unless the operands (including their drift) are disjoint.
    fn separated_union(&self, step: &BrepStep) -> bool {
        if !matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union })
            || !step.inputs.iter().any(|key| self.bodies[key].chamfer_weld.local.is_some()) {
            return false;
        }
        for (i, key) in step.inputs.iter().enumerate() {
            let a = &self.bodies[key];
            let Some(ca) = a.checked else { return false };
            let (lo, hi) = ca.bounds;
            for other in &step.inputs[..i] {
                let b = &self.bodies[other];
                let Some(cb) = b.checked else { return false };
                let (l, h) = cb.bounds;
                let padding = a.chamfer_weld.distance + b.chamfer_weld.distance;
                if !(0..3).any(|j| hi[j] + padding < l[j] || h[j] + padding < lo[j]) {
                    return false;
                }
            }
        }
        true
    }

'''+s[i:]
s=s.replace('            let mut inherited_unmeasured', '            let separated = self.separated_union(step);\n            let mut inherited_unmeasured')
s=s.replace('BrepOp::Mirror { keep: true, .. } => { weld.add_copy(); weld.local = None; }','''BrepOp::Mirror { keep: true, plane, center } => {
                            if weld.local.is_some() {
                                let n = mirror_normal(plane);
                                let apart = query::bounds(&self.kernel, &mut (*prev.body).clone()).is_ok_and(|(lo, hi)| {
                                    (0..3).any(|i| n[i] != 0. && (hi[i] + weld.distance < center[i]
                                        || lo[i] - weld.distance > center[i]))
                                });
                                if !apart { weld.local = None; }
                            }
                            weld.add_copy();
                        }''')
s=s.replace('                        // Further cuts can undo cancellations in a signed integral.','                        BrepOp::Boolean { .. } if separated => {}')
p.write_text(s)
p=d/'ops/weld.rs'
s=p.read_text().replace('        self.local = None;\n        self.volume +=', '        self.local = self.local.zip(other.local).map(|(a,b)| [a[0]+b[0],a[1]+b[1]]);\n        self.volume +=')
p.write_text(s)
p=Path('crates/model/tests/chamfer_weld/main.rs')
p.write_text(p.read_text().replace('"new" | "open" | "Place"', '"new" | "open" | "Place" | "Mirror" | "Union" | "Circular" | "Linear"'))
