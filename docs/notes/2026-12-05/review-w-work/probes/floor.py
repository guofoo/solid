from pathlib import Path
o=Path(__file__).resolve().parents[1];d=o/'diag'
p=d/'crates/engine/src/exact/measure.rs'
s=p.read_text().replace('let tolerance = 1e-13 * self.size.powi(3);','let tolerance = 1e-13 * self.size.powi(3);\n        let (mut stopped,mut cap,mut all_abs,mut floor_abs,mut floor_signed)=(0usize,0usize,0.0f64,0.0f64,0.0f64);')
s=s.replace('high = high.plus(h, 1.);','let dv=h.0[1]-l.0[1]; all_abs+=dv.abs(); if differ>tolerance { if depth>=12{cap+=1;}else{stopped+=1;} floor_abs+=dv.abs(); floor_signed+=dv; }\n                    high = high.plus(h, 1.);')
s=s.replace('let sign = if face.along == 1 { -1. } else { 1. };','if std::env::var_os("W_FLOOR").is_some(){ eprintln!("LEAVES face={f} stopped={stopped} depth12={cap} all_abs={all_abs:.15e} floor_abs={floor_abs:.15e} floor_signed={floor_signed:.15e} face_signed={:.15e}",high.0[1]-low.0[1]); }\n        let sign = if face.along == 1 { -1. } else { 1. };')
s=s.replace('out.centre_error = if volume.abs()', 'if std::env::var_os("W_FLOOR").is_some() { eprintln!("COMPONENTS v={volume:.15} spread={:.15e} rounding={:.15e} residual_area={miss:.15e} mspread={:?}",spread.0[1],1e-13*rounding,spread.0); }\n    out.centre_error = if volume.abs()')
p.write_text(s)
(d/'crates/model/examples/review_display.rs').write_bytes((o/'probes/display.rs').read_bytes())
