from pathlib import Path
import os
d=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
(d/'refined.rs').write_text(s)
trace=(d/'net_evidence.rs').read_text().replace('let ends=', '''let gn=match g.kind(){
                    CurveKind::Line(l)=>l.base().gw_nurb(),CurveKind::BSpline(q)=>q.gw_nurb(),_=>None};
                if let Some(gn)=gn{
                    let pts=gn.cpts().iter().map(|c|[c.x,c.y,c.z,if gn.is_rational(){c.w}else{1.}]).collect::<Vec<_>>();
                    eprintln!("GENERATOR\\t{ii}\\t{:?}\\t{:?}\\t{:?}\\t{pts:?}",gn.degree(),gn.knots(),[d.min().y,d.max().y]);
                }
                let ends=''')
p.write_text(s.replace('    let why = || {',trace+'    let why = || {',1).replace('        if d_bound > budget_d {','        eprintln!("DROUND {wall} {d_round} {d_bound} {budget_d}");\n        if d_bound > budget_d {').replace('    if bound.distance > budget_d','    eprintln!("LIMIT {wall} {budget_a} {} {}",bound.angle,bound.spacing_angle);\n    if bound.distance > budget_d'))
