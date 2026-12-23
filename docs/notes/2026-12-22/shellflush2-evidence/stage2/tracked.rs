#[test]
fn tracked_shells() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for line in std::fs::read_to_string(
        std::path::Path::new(&std::env::var("P").unwrap()).join("m-tracked.tsv"),
    )
    .unwrap()
    .lines()
    .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] == "[]" {
            continue;
        }
        let d = solid_model::Document::open(&root.join(f[0])).unwrap();
        for id in f[2].trim_matches(['[', ']']).split(',') {
            let id = id.trim().parse().unwrap();
            if let Some(s) = d.tagged_solid_of(id) {
                for (j, mut e) in [
                    solid_engine::MeshEngine::new(),
                    solid_engine::MeshEngine::mesh_only(),
                ]
                .into_iter()
                .enumerate()
                {
                    let result = e.build_within(&s, std::time::Duration::from_secs(120));
                    let word = match result {
                        Ok(m) => format!("{}\t{}\t{}", m.exact, m.volume, m.area),
                        Err(err) => format!("err\t-\t{}", err.message),
                    };
                    eprintln!("TRACK\t{}\t{id}\t{j}\t{word}", f[0]);
                }
            } else {
                eprintln!("TRACK\t{}\t{id}\t-\tmissing\t-\t-", f[0]);
            }
        }
    }
}
