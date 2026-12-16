from pathlib import Path
import os,subprocess as sub,hashlib,sys
root=Path(os.environ['REVIEW'])
defs=Path('crates/model/tests/round_part_dimensions.rs').read_text()
s=(root/'add.rs').read_text()+'\n'+defs[defs.index('fn query'):defs.index('fn xy')]+defs[defs.index('fn two_holes'):defs.index('#[test]\nfn the_far')]
for which in sys.argv[1:]:
 tree=root/('cuts' if which.startswith('head') else 'control')
 os.environ.update(DRAW=which,CARGO_TARGET_DIR=str(tree/'target'),CARGO_BUILD_JOBS='4',RUST_TEST_THREADS='4')
 dest=tree/'crates/model/tests/reviewer.rs';assert not dest.exists()
 try:
  dest.write_text(s.replace('join("files")','join("batch2")'))
  sub.run(['bash','-c','. "$FIRST/review-run.sh"; review_run '+which+' cargo test --offline --release -p solid-model --test reviewer -- review_volumes --nocapture --test-threads=1'],cwd=tree,check=True)
 finally:
  assert dest.read_text()==s.replace('join("files")','join("batch2")');dest.rename(root/(which+'.rs'))
