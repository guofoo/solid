from pathlib import Path
d=Path(__file__).parent
s=(d/'net.rs').read_text()
i=s.index('    for (x, y, expected) in rows {')
a=s[:i]
s=s[i:].replace('    for (x, y, expected) in rows {','''    let mut bad=vec![];
    for (x, y, expected) in rows {
        if std::panic::catch_unwind(|| {''').replace('        if m.exact {','''        let (v, a) = (m.shown_volume(0.), m.shown_area(0.));
        println!("ROW\\t{x}\\t{y}\\t{expected:?}\\t{}\\t{:?}\\t{}\\t{}\\t{}\\t{}",m.exact,m.approximation_reason().map(reason_of),v.value,v.error,a.value,a.error);
        if m.exact {''')
s=s.replace('            assert_eq!(expected, Exact, "({x},{y})");','')
i=s.index('            let AtSize(reason) = expected')
j=s.index('            let (v, a)',i)
s=s[:i]+s[j:]
s=s[:s.rfind('    }\n}')]+'''        }).is_err() {bad.push((x,y));}
    }
    assert!(bad.is_empty(),"{bad:?}");
}
'''
(d/'netall.rs').write_text(a+s)
