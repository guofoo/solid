
#[test]
fn be_unknown_side_is_never_guessed() {
    let mut origins = Origins::default();
    let mut tag = NodeTag::new(3, "Loft 1");
    tag.loft_sections = vec![1,2];
    tag.curves = vec![(7,"Line 7".into()),(8,"Line 8".into())];
    origins.lofts.insert(3);
    origins.loft_sides.insert(3, vec![None,Some(0)]);
    origins.owners.insert([1;32],Some(tag));
    let side = |i| origins.translate(&g::edges::FaceName{origin:[1;32],role:g::edges::Role::Side(i)});
    assert_eq!(side(1).unwrap().0.curve, Some(7));
    assert_eq!(side(0), None, "unproved side guessed");
}
