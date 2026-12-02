
#[cfg(test)]
#[test]
fn probe_e_a_failed_or_deleted_feature_and_its_sketch() {
    let mut s = State::default();
    let profile = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(profile, Outline::Circle { center: [0., 10.], radius: 4. }).unwrap();
    let f = s.doc.extrude(profile, 10.).unwrap();
    s.selection.clear();
    s.failures.insert(f, solid_engine::BuildError::new("injected failure"));
    eprintln!("PROBE hidden sketch: feature failed -> sketch_look {:?}", s.sketch_look(profile));
    s.failures.clear();
    s.selection = vec![f];
    let (survivors, _, _) = s.doc.delete_features(&[f]).unwrap();
    s.selection = survivors;
    eprintln!("PROBE hidden sketch: after delete, selection {:?}", s.selection);
    s.selection.clear();
    eprintln!("PROBE hidden sketch: feature deleted -> sketch exists {} parent {:?} sketch_look {:?}", s.doc.item(profile).is_some(), s.doc.parent_of(profile), s.sketch_look(profile));
}
