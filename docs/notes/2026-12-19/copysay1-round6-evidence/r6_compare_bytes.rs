use solid_model::Document;

#[test]
fn compare_each_distinct_record_free_file_to_86f62933() {
    let baseline = std::fs::read(std::env::var_os("R5_BASELINE").unwrap()).unwrap();
    let mut files = 0;
    let mut bytes = 0;
    for text in std::str::from_utf8(&baseline).unwrap().split('\0') {
        assert!(!text.contains("removed_repeats"));
        let doc = Document::from_json(text).unwrap();
        assert_eq!(doc.to_json(), text);
        // Bypass reuse of original bytes as well.
        assert_eq!(doc.file_snapshot().into_document().to_json(), text);
        files += 1;
        bytes += text.len();
    }
    println!("{} files, {} bytes match on unchanged and fresh serialization", files, bytes);
}
