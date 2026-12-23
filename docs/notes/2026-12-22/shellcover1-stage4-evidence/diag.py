from pathlib import Path
import difflib
d=Path(__file__).parent
def diff(p,s):
 p='crates/engine/src/'+p
 return ''.join(difflib.unified_diff(Path(p).read_text().splitlines(True),s.splitlines(True),'a/'+p,'b/'+p))
p='mesh_engine.rs'
s=Path('crates/engine/src/'+p).read_text()
i=s.index('                crate::shell::aperture::check')
s=s[:i]+'''                eprintln!("BODY {} {} {} closed={} check={:?}",match construction {Construction::Direct(_)=>"direct",Construction::Difference(_)=>"difference",Construction::Sampled=>"sampled"},input.triangle_count(),mesh.triangle_count(),crate::shell::closed(&mesh),crate::shell::check_volume(&input,&mesh).map_err(|e|e.message));
'''+s[i:]
a=diff(p,s)
p='shell/aperture.rs'
s=Path('crates/engine/src/'+p).read_text().replace('        let mut levels:', '''        let area=|ts:&[Triangle]|ts.iter().map(|&[[a,b],[c,d],[e,f]]|((c-a)*(f-b)-(d-b)*(e-a)).abs()*0.5).sum::<f64>();
        eprintln!("APERTURE {} {} area={} cap={} reach={} eps={}",face.len(),cap.len(),area(&face),area(&cap),reach,eps);
        let mut gap=0_f64;
        let mut levels:''').replace('                        if clear(p)', '''                        gap=gap.max(end-left);
                        if clear(p)''').replace('        return Err(covered());','        eprintln!("NO OPENING gap={gap}"); return Err(covered());')
(d/'diag.diff').write_text(a+diff(p,s))
