from pathlib import Path
p=Path('vendor/csg_brep_model/src/engine.rs')
s=p.read_text()
i=s.index('    fn separated_union(');z=s.index('    fn evict(',i)
s=s[:i]+'''    fn separated_union(&self, step: &BrepStep) -> bool {
        use makepad_csg_brep::{query::face::p1::calculate_shell_bounding_box, topology::brep::p1::shells};
        if !matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union })
            || !step.inputs.iter().all(|key| self.bodies.get(key).is_some_and(|b| b.chamfer_weld.local.is_some())) {
            return false;
        }
        // A circular pattern can fill a previous union's bounding box
        // without coming close to any of its shells.
        let mut k = self.kernel.renewed(seed(&step.key));
        let mut boxes: Vec<([f64; 3], [f64; 3])> = Vec::new();
        for key in &step.inputs {
            let input = &self.bodies[key];
            let pad = input.chamfer_weld.distance;
            let Ok(parts) = shells(&mut k, &input.body, None) else { return false };
            if parts.is_empty() { return false; }
            let previous = boxes.len();
            for shell in parts {
                let Ok(b) = calculate_shell_bounding_box(&mut k, &input.body, shell, true) else { return false };
                let (a, b) = (b.min(), b.max());
                let lo = [a.x - pad, a.y - pad, a.z - pad];
                let hi = [b.x + pad, b.y + pad, b.z + pad];
                if boxes[..previous].iter().any(|(l,h)| !(0..3).any(|j| hi[j] < l[j] || h[j] < lo[j])) {
                    return false;
                }
                boxes.push((lo,hi));
            }
        }
        true
    }

'''+s[z:]
p.write_text(s)
