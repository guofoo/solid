from pathlib import Path
p=Path('crates/engine/tests/shell_far.rs')
s=p.read_text().replace('            4e6 => AtSize(TRIANGLE_CHECK),','''            // The stored net exceeds what remains after charging the
            // parent. Before this proof the triangle check refused it.
            4e6 => AtSize(UNPROVED),''')
s=s.replace('            let mut cap=0f64;', '''            // On the triangle route, measure the roof and the open
            // bottom ring. Allow 0.02 mm on the polygonal rim.
            let mut cap=0f64;''').replace('            let AtSize(reason)', '''            assert!((20. - cap - 2.).abs() <= 1e-6 && (12. - rim - 2.).abs() <= 0.02,
                "({x},{y}) roof at {cap}, opening radius {rim}");
            let AtSize(reason)''')
p.write_text(s)
