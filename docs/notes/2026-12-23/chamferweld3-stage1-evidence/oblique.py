from pathlib import Path
p=Path(__file__).parent/'w3_law.rs'
s=p.read_text()
start=s.index('fn flux(')
end=s.index('fn cavity')
s=s[:start]+s[start:end].replace('dim: usize','u: P3').replace('''if i == dim {
                        (j as f64 - (n - 1) as f64 / 2.) * dist
                    } else {
                        0.
                    }''','''u[i]*(j as f64 - (n - 1) as f64 / 2.)*dist''').replace('''if i == dim {
                    (n - 1) as f64 * dist / 2.
                } else {
                    0.
                }''','''u[i]*(n-1) as f64*dist/2.''')+s[end:]
s=s.replace('Some(flux(l, s, r, dim, dist, n, h))','Some(flux(l,s,r,std::array::from_fn(|i|if i==dim{1.}else{0.}),dist,n,h))')
s=s.replace('    for op in ["cross"', '''    for (name,u) in [("XZ",[0.8,0.,0.6]),("YZ",[0.,-0.6,0.8])] {
        for n in [2,3,5] {
            for angle in [0.,45.] {
                let r=[angle,0.,0.];let dist=20000.;let s=1.999955;
                let mut d=Document::new();
                let (ch,h)=stock(&mut d,30.,s);
                d.set_rotation(ch,r);
                let mut ids=vec![ch];
                let h=Hand{c:rot_xyz(h.c,r),..h};let mut total=h;
                for j in 1..n {
                    let c=d.duplicate(&[ch])[0];
                    let shift=u.map(|a|a*dist*j as f64);
                    d.set_position(c,shift);d.set_rotation(c,r); ids.push(c);
                    total=add_disjoint(total,Hand{c:add_p3(h.c,shift),..h});
                }
                let pat=d.combine(CombineMode::Union,&ids).unwrap();
                let q=rot_xyz([1.,1.,19.],r);
                let cut=boxcut(&mut d,pat,q,[2.;3],r);
                let out=sub(total,8.,q,0.);
                record(&mut f,&format!("R{angle}_L30_g45_{name}_{n}_20000"),d,cut,out,Some(flux(30.,s,r,u,dist,n,out)));
            }
        }
    }
    for op in ["cross"''')
p.write_text(s)
