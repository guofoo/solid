
#[test]
fn read_the_four_before_pinning() {
    let mut count=0;
    let mut failures = Vec::new();
    for c in cases::reduction().into_iter().chain(cases::related()) {
        if !(c.shape==Shape::Draft || c.shape==Shape::Single && (c.slope==0.01 || c.slope==0.05)) {continue}
        assert!(matches!(expected(c),Route::Refused(_)));
        let m=MeshEngine::new().build_within(&document::recipe(c), Duration::from_secs(120)).unwrap();
        let [v,a]=[m.shown_volume(0.),m.shown_area(0.)];
        let [hv,ha]=planes::figures(c);
        eprintln!("ROW\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",c.shape,c.slope,c.wall,m.exact,v.readable(None).unwrap(),shown_step(v.error),a.readable(None).unwrap(),shown_step(a.error),m.volume,hv,m.volume-hv,m.area,ha,m.area-ha);
        assert!(!m.exact && (m.volume-hv).abs()<1e-6 && (m.area-ha).abs()<1e-6);
        check_geometry(c,&m,hv,&mut failures);
        count+=1;
    }
    assert_eq!(count,4);
    assert!(failures.is_empty(),"{failures:?}");
}
