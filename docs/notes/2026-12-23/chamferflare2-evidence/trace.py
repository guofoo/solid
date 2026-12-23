from pathlib import Path
p=Path('crates/engine/src/finish.rs')
s=p.read_text().replace('if !blend.rails.iter().all(|rail| rail.complete(result)) {','if !blend.rails.iter().all(|rail| rail.complete(result)) { eprintln!("bad contact {size} {round} {:?}", blend.rails.iter().filter(|r| !r.complete(result)).collect::<Vec<_>>());').replace('.ok_or("unverified end")?', '.ok_or_else(|| {eprintln!("missing trim {size} {:?} {end:?}",c); "unverified end"})?')
p.write_text(s)
p=Path('crates/engine/src/finish/rails.rs')
s=p.read_text().replace('pub(super) struct End', '#[derive(Debug)]\npub(super) struct End').replace('a.distance(b).min(c.distance(b))','a.distance(b).max(c.distance(b))')
p.write_text(s)
