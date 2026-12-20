from pathlib import Path
p=Path('crates/engine/src/bindings.rs')
s=p.read_text().replace('''        Some((self.grid_centre(i,u,v)?, u, v))''','''        let centre = match name {
            Some(n) if self.joined_instance(i, n) => self.seed_centre(i, n)?,
            _ => self.grid_centre(i,u,v)?,
        };
        Some((centre, u, v))''')
s=s.replace('    pub(crate) fn outer_rim_centre(&self,i:usize) -> Option<crate::P3> {','''    pub(crate) fn outer_rim_centre(&self,i:usize, name: Option<&PickName>) -> Option<crate::P3> {
        if name.is_some_and(|n| self.joined_instance(i, n)) { return None; }''').replace('self.outer_rim_centre(i).or_else','self.outer_rim_centre(i, Some(name)).or_else')
s=s.replace('''        let p = self.project_named_entry(i, name, at).ok_or_else(|| BuildError::stale_pick("The named face is no longer flat."))?.point;''','''        let p = self.project_named_entry(i, name, at).ok_or_else(|| {
            if self.joined_instance(i, name) {
                BuildError::missing_pick(format!("{} is gone. The saved pick needs a replacement.", name.description))
                    .lost_as(crate::LostAs::Gone)
            } else { BuildError::stale_pick("The named face is no longer flat.") }
        })?.point;''')
p.write_text(s)
p=Path('crates/engine/src/hole_placement.rs')
s=p.read_text().replace('mesh.outer_rim_centre(index)','mesh.outer_rim_centre(index, name)').replace('        if count < 2 { return None; }','''        // The joined triangles cannot give the room for a row on just this copy.
        if count < 2 || self.name.as_ref().is_some_and(|n| self.mesh.joined_instance(self.face as usize, n)) { return None; }''')
p.write_text(s)
p=Path('crates/engine/src/radial_hole.rs')
s=p.read_text().replace('fn for_pick(&self, mesh: &Mesh, name:','fn for_pick(&self, mesh: &Mesh, i: usize, name:').replace('.for_pick(self, ','.for_pick(self, i, ').replace('.for_pick(mesh, ','.for_pick(mesh, i, ')
s=s.replace('        if name.fixed_to.is_empty() { return Some(out); }','''        let joined = mesh.joined_instance(i, name);
        if name.fixed_to.is_empty() && !joined { return Some(out); }''')
s=s.replace('''        Some(out)
    }

    pub(crate) fn missing_limits''','''        if joined {
            // Reorient first. The contributor's axial ends can be internal
            // to the union and have no cap to name on the finished body.
            let limits = mesh.seed_limits(name, out.center, out.axis)?;
            for j in 0..2 {
                if (out.datum[j] - limits[j]).abs() > 1e-7 { out.ends[j] = None; }
            }
            [out.low, out.high] = limits;
            out.datum = limits;
            out.exact_datum = Some(limits);
        }
        Some(out)
    }

    pub(crate) fn missing_limits''')
s=s.replace('''                BuildError::stale_pick(format!("{} is no longer cylindrical. {help}", self.face.description))''','''                if mesh.joined_instance(i, &self.face) {
                    return BuildError::missing_pick(format!("{} is gone. {help}", self.face.description))
                        .with_feature(&self.label).lost_as(crate::LostAs::Gone);
                }
                BuildError::stale_pick(format!("{} is no longer cylindrical. {help}", self.face.description))''')
p.write_text(s)
