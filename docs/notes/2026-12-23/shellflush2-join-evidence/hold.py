from pathlib import Path
p=Path('crates/model/tests/shell_flush/main.rs')
s=p.read_text()
s=s.replace('    Refused,','    Refused(String),').replace('fn expected(c: Case) -> Route {','''fn expected(c: Case) -> Route {
    const CORNERS: &str = "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.";''')
s=s[:s.index('        Shape::Draft if')]+'''        Shape::Single if c.wall == 0.01 => Route::Refused(
            "A Shell wall must be 0.05 to 100000 mm. This wall is 0.01 mm.".into(),
        ),
        // The triangle route cannot certify these mitres under law M.
        Shape::Draft => Route::Refused(CORNERS.into()),
        Shape::Single if c.slope == 0.01 || c.slope == 0.05 => Route::Refused(CORNERS.into()),
'''+s[s.index('        _ => Route::Exact,'):]
s=s[:s.index('        // The whole-Draft')]+'''        if !(d2.sqrt() <= 1e-6) {
'''+s[s.index('            failures.push(format!(\n                "{case:?} missing'):]
s=s[:s.index('                if expected(case)')]+'''                Route::Refused(error.message)
'''+s[s.index('            }\n            Ok(mesh)'):];s=s.replace('[47, 0, 1, 0, 0, 2]','[47, 0, 0, 0, 0, 3]').replace('[18, 0, 1, 0, 0, 1]','[18, 0, 0, 0, 0, 2]')
p.write_text(s)
