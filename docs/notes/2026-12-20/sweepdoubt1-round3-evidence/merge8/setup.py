from pathlib import Path as P
import os
d=P(os.environ['D']);w=P(os.environ['W'])
for dest in ['main','mix']:
 for rel in ['','crates/engine','crates/model']:
  f=P(dest)/rel/'Cargo.toml';f.parent.mkdir(exist_ok=True,parents=True)
  f.write_text((d/'short7/copy'/rel/'Cargo.toml').read_text().replace('short-',dest+'8-').replace('shortmeasure',dest+'measure8'))
for path in [P('main/src/bin'),d/'src/bin']:
 (path/'controls8.rs').write_text(P('controls.rs').read_text().replace('CASES',str(w/'crates/engine/tests/common/facet_cases.rs')))
P('main2').symlink_to(d/'main2',target_is_directory=True)
