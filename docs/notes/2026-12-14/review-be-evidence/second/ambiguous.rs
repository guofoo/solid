
#[test]
fn be_collapsed_rectangle_has_no_unique_line() {
    // At zero width there is no horizontal edge. Two vertical edges coincide.
    let rect = crate::Outline::Rect {center: [0.,0.], size:[0.,10.]};
    if let Some((_, roles))=loft_rectangle(&rect) {
        assert_eq!(roles,vec![None;4]);
    }
}
