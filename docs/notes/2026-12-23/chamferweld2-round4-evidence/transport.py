from pathlib import Path
src=Path('vendor/csg_brep_model/src')
p=src/'engine.rs'
t=p.read_text().replace('struct Kept {','''struct Kept {
    // A tangency can first snap when two copies are joined.
    chamfered: bool,''')
t=t.replace('!step.inputs.iter().any(|key| self.bodies.get(key).is_some_and(|b| b.chamfer_weld.distance > 0.))','!step.inputs.iter().any(|key| self.bodies.get(key).is_some_and(|b| b.chamfered || b.chamfer_weld.distance > 0.))')
t=t.replace('            let mut inherited_unmeasured', '''            let mut chamfered = matches!(step.op, BrepOp::Chamfer { .. });
            let mut inherited_unmeasured''')
t=t.replace('                    let mut weld = prev.chamfer_weld;', '''                    if matches!(step.op, BrepOp::Mirror { .. } | BrepOp::Place { .. } | BrepOp::Boolean { mode: BoolMode::Union }) {
                        chamfered |= prev.chamfered;
                    }
                    let mut weld = prev.chamfer_weld;''')
t=t.replace('''                });
            }
            let chamfer_unmeasured''','''                });
            } else if chamfered && matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union } | BrepOp::Mirror { keep: true, .. }) {
                self.chamfer_weld.joined(&self.kernel, &body);
            }
            let chamfer_unmeasured''').replace('Kept { body, checked','Kept { chamfered, body, checked')
p.write_text(t)
p=src/'ops/weld.rs'
t=p.read_text()
i=t.index('    pub(crate) fn include')
t=t[:i]+'''    // A rail and an arc can still be distinct on both input shells
    // but share a vertex on the join. Charge the resulting skin at
    // this new displacement, including in any later copies.
    pub(crate) fn joined(&mut self, k: &Kernel, body: &Body) {
        if let Ok(d) = separation(k, body, None, self.distance) {
            if d > self.distance {
                self.distance = d;
                if let Ok(area) = brep_area(k, &mut body.clone(), 1e-9) {
                    self.volume = self.volume.max(area * d);
                }
            }
        }
    }

'''+t[i:]
t=t.replace('corners: &HashSet<VertexId>', 'corners: Option<&HashSet<VertexId>>').replace('end.filter(|v| corners.contains(v))','end.filter(|v| corners.is_none_or(|set| set.contains(v)))').replace('            let rounding = 128.', '''            // On a join without a bevel map, only count incidences
            // inside the kernel vertex's own tolerance. An untrimmed
            // carrier can extend well past the end of a split edge.
            if corners.is_none() && shift > body.vertex(v)?.tolerance {
                continue;
            }
            let rounding = 128.''').replace('separation(k, result, &boundary.corners, distance)?','separation(k, result, Some(&boundary.corners), distance)?')
p.write_text(t)
