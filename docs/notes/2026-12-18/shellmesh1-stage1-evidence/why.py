from pathlib import Path
import shutil
d=Path('detail');shutil.copytree('motion',d,dirs_exist_ok=True)
f=d/'classes.rs';s=f.read_text().replace('                let restored = points.place(v, &previous);','''                println!("rejected {} {} {} {:?} {:?}",v,reason,class,points.real(v),points.approx(v));
                let restored = points.place(v, &previous);''').replace('                refused[0] += 1;\n                continue;', '''                println!("no_place {} {} {:?}",v,class,points.real(v));
                refused[0] += 1;
                continue;''')
f.write_text(s)
f=d/'cells.rs';s=f.read_text().replace('                let decided = if at_seam[root] {','''                if ins>0 && (outs>0 || at_seam[root]) {println!("conflict operand {operand} root {root} seam {} in {ins} out {outs} area2 {in_area} {out_area}",at_seam[root]);}
                let decided = if at_seam[root] {''');f.write_text(s)
