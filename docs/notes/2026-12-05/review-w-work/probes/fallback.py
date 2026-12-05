from pathlib import Path
o=Path(__file__).resolve().parents[1];d=o/'diag'
p=d/'crates/engine/src/exact/measure.rs';s=p.read_text();old='if let Some(why) = why {'
assert s.count(old)==1
s=s.replace(old,'let why = if index==0 && std::env::var_os("W_UNKNOWN").is_some(){Some("review-only: unknown first face".to_string())}else{why};\n        '+old)
old='let ids = brep::p1::faces(b, None).msg()?;';assert s.count(old)==1
s=s.replace(old,'if std::env::var_os("W_FAIL_WALK").is_some(){return Err("review-only: unable to walk body".to_string());}\n    '+old)
old='x = add(x, delta);\n            if norm(delta) <= 1e-15 * (1. + norm(x)) {'
assert s.count(old)==2
s=s.replace(old,'x = add(x, delta);\n            if steps==30 && std::env::var_os("W_TOPO").is_some() && norm(delta)>1e-15*(1.+norm(x)) {static CNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0); if CNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed)<12{eprintln!("EXHAUSTED finite=true last_delta={:.15e} criterion={:.15e}",norm(delta),1e-15*(1.+norm(x)));}}\n            if norm(delta) <= 1e-15 * (1. + norm(x)) {',1)
p.write_text(s)
