from timed import *
import difflib
D=R/'head'
rel='app/src/refresh/tests/field_numbers/intent.rs'
p=D/rel
old=p.read_text();assert old==pathlib.Path(rel).read_text()
new=old+(R/'eventtests.rs').read_text()
diff=R/'reviewevents.diff'
diff.write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel)))
sp.run(['git','apply',str(diff)],cwd=D,check=True)
try:ret=run(sys.argv[1], 'cargo test --release --offline -p solid -- review_bt_clipboard_and_composition --nocapture'.split(),D,dict(os.environ,CARGO_TARGET_DIR=str(D/'target')))
finally:
 sp.run(['git','apply','-R',str(diff)],cwd=D,check=True)
 assert p.read_bytes()==pathlib.Path(rel).read_bytes()
sys.exit(ret)
