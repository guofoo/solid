from pathlib import Path
import os
d=Path(os.environ['D'])
p=Path('crates/engine/tests/shell_far.rs')
s=p.read_text()
i=s.index('            let post = ext')
j=s.index('\n        }',i)
a=s[i:j].replace('            ','    ').replace('cx','x').replace('cy','y')
s=s[:i]+'            post_at(cx, cy)'+s[j:]
s=s.replace('fn part(stock:', 'fn post_at(x: f64, y: f64) -> Solid {\n'+a+'\n}\n\nfn part(stock:')
s+=(d/'engine_test.rs').read_text().replace('        if m.exact {','        if m.exact {').replace('            let AtSize(reason)','''            let mut cap=0f64;
            let mut rim=f64::INFINITY;
            for (_,tri) in m.face_triangles() {
                for p in tri {
                    let r=(p[0]-x).hypot(p[1]-y);
                    if r<9.65 && p[2] < 19. {cap=cap.max(p[2]);}
                    if p[2].abs()<1e-6 {rim=rim.min(r);}
                }
            }
            eprintln!("TRIWALL\\t{x}\\t{y}\\t{cap}\\t{rim}");
            let AtSize(reason)''')
p.write_text(s)
