from pathlib import Path
def replace(path,a,b):
 p=Path(path);s=p.read_text();assert a in s,(path,a);p.write_text(s.replace(a,b))
def section(path,a,b,new):
 p=Path(path);s=p.read_text();i=s.index(a);p.write_text(s[:i]+new+s[s.index(b,i):])
e='crates/engine/src/'
section(e+'exact/recipe.rs','            if !valid(thickness) {\n                return Err(explain(format!(\n                    "the {thickness} mm shell wall','            crate::shell::check_cavity','')
replace(e+'exact.rs','pub(crate) const DISPLAY_CHORD','pub(crate) use recipe::supported_length;\npub(crate) const DISPLAY_CHORD')
replace(e+'shell.rs','    let mut normals = open.iter().copied()', '''    // Both evaluators enter here. A wall outside the verified range
    // cannot be rescued by falling back to a mesh (N-443).
    if !crate::exact::supported_length(thickness) {
        return Err(BuildError::new(format!(
            "A Shell wall must be 0.05 to 100000 mm. This wall is {thickness} mm."
        )));
    }
    let mut normals = open.iter().copied()''')
section(e+'shell/closure.rs','    let mut found = HashMap::new();','        if a == b {','''    // Every close neighbour must belong to the same group, and every
    // member of that group must be a neighbour. A-B-C with A too far
    // from C therefore fails in any order. Pick representatives by
    // position so that splitting a remaining T is independent of ids.
    let mut ends: Vec<_> = edges.iter().flat_map(|&(a,b,_)| [a,b]).collect();
    ends.sort_unstable_by(|&a,&b| {
        let (p,q)=(mesh.vertices[a],mesh.vertices[b]);
        p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y)).then(p.z.total_cmp(&q.z))
    });
    ends.dedup();
    let mut group = HashMap::new();
    let mut sizes = HashMap::<usize,usize>::new();
    for i in ends {
        let p = mesh.vertices[i];
        let v = p - origin;
        let [x, y, z] = [v.x, v.y, v.z].map(|c| (c / reach).floor() as i64);
        let mut root = i;
        let mut near = 0;
        for a in x - 1..=x + 1 {
            for b in y - 1..=y + 1 {
                for c in z - 1..=z + 1 {
                    if let Some(bucket) = cells.get(&[a, b, c]) {
                        for &j in bucket {
                            if p.distance(mesh.vertices[j]) <= reach && !distinct.contains(&(i.min(j), i.max(j))) {
                                if near != 0 && root != group[&j] { return false; }
                                root = group[&j];
                                near += 1;
                            }
                        }
                    }
                }
            }
        }
        let size = sizes.entry(root).or_default();
        if near != *size { return false; }
        *size += 1;
        group.insert(i,root);
        cells.entry([x,y,z]).or_default().push(i);
    }
    for (a,b,_) in edges {
        *a = group[a];
        *b = group[b];
''')
replace(e+'shell/closure.rs','cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));','''cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // Two distinct vertices at the same parameter cannot both
        // subdivide this interval into pieces of positive length.
        if cuts.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            pieces.push((a,b,face));
            continue;
        }''')
p=e+'digits.rs'
replace(p,'/// The step a number that can be off','''// The uncertainty alone, before the display's decimal limit.
fn doubt_step(error: f64) -> f64 {
    if error > 0. && error.is_finite() {
        10f64.powf((2. * error).log10().ceil())
    } else {
        0.
    }
}

/// The step a number that can be off''')
section(p,'    const FINEST: f64','}\n\n/// `value` rounded','    doubt_step(error).max(1e-3)\n')
replace(p,'Some(span) => shown_step(self.error) < span,','Some(span) => doubt_step(self.error) < span,')
replace(p,'    /// Widths in the body','''    /// Separation of the two supporting planes of the evaluated
    /// triangles. Translation cancels, even far from the origin.
    pub fn shown_span(&self, axis: P3) -> f64 {
        let [lo, hi] = self.facet_bounds;
        for i in 0..3 {
            if axis[i].abs() == 1. && axis[(i+1)%3] == 0. && axis[(i+2)%3] == 0. {
                return hi[i]-lo[i];
            }
        }
        let mut lower = f64::INFINITY;
        let mut upper = f64::NEG_INFINITY;
        for p in &self.source_positions {
            let d = (p[0]-lo[0])*axis[0] + (p[1]-lo[1])*axis[1] + (p[2]-lo[2])*axis[2];
            lower = lower.min(d);
            upper = upper.max(d);
        }
        upper - lower
    }

    /// Widths in the body''')
p='app/src/mass_properties.rs'
replace(p,'    centre: (P3, f64),','''    centre: (P3, f64),
    // A cached nested measure may be turned after evaluation.
    approximate: Option<std::sync::Arc<Mesh>>,''')
replace(p,'fn from_mesh(mesh: &Mesh,','fn from_mesh(mesh: &std::sync::Arc<Mesh>,')
replace(p,'            centre: mesh.shown_centre(sketch_miss),','''            centre: mesh.shown_centre(sketch_miss),
            approximate: (!mesh.exact).then(|| mesh.clone()),''')
replace(p,'unwrap_or_else(|| "unavailable".into())','unwrap_or_else(|| "—".into())')
section(p,'        // Centre coordinates','            measure_text(Bounded','''        let point = apply(world, self.centre.0);
        let coordinates = [0, 1, 2].map(|i| {
            // Only an approximate body's doubt can exhaust a coordinate.
            // An exact centre keeps its normal display rounding.
            let [x,y,z,_] = world[i];
            let span = self.approximate.as_ref().map_or(f64::INFINITY, |mesh| mesh.shown_span([x,y,z]));
''')
p='app/src/parts.rs'
replace(p,'                (format!("Edge {origin}, {qualifier}{} mm", show_number(edge.length)),','''                let length = crate::fields::measure_text(solid_engine::Bounded { value: edge.length, error: 0. }, None)
                    .map_or_else(|| "length unavailable".into(), |n| format!("{qualifier}{n} mm"));
                (format!("Edge {origin}, {length}"),''')
section(p,'        for (n, noun, total, error, unit, approximate)','                parts.push(match &reach','''        for (n, noun, total, error, unit, quantity, approximate) in [
            (count, "edge", length, 0., "mm", "length", approximate_edges),
            (self.inputs().parts().len() - count, "face", area, area_error, "mm2", "area", approximate_faces),
        ] {
            if n > 0 {
                let suffix = if n == 1 { "" } else { "s" };
                let qualifier = if approximate { "about " } else { "" };
                let measure = solid_engine::Bounded { value: total, error };
                let Some(figure) = crate::fields::measure_text(measure, None) else {
                    parts.push(format!("{n} {noun}{suffix}, {quantity} unavailable"));
                    continue;
                };
''')
section('app/src/health.rs','        // With several failures, the part','        let history = self.history.part_containing','''        // The part summary names the surviving root. Properties may
        // instead be measuring the stock at an earlier failed row.
''')
