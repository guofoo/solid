from pathlib import Path
import os,subprocess,re
o=Path(os.environ['O']);repo=Path.cwd()
status=subprocess.run(['git','status','--porcelain=v1'],capture_output=True,text=True,check=True).stdout
print('HEAD',subprocess.check_output(['git','rev-parse','--short','HEAD'],text=True).strip(),'tracked/untracked status',repr(status));assert not status
ls=subprocess.check_output(['ps','-axo','pid=,comm='],text=True)
active=[l.strip() for l in ls.splitlines() if ((str(repo)+'/target/release/') in l or (str(o)+'/base/tree/target/release/') in l) and (l.endswith('/solid') or 'review_i_' in l)]
print('live review app or throwaway Rust test:',active)
demo=(o/'demo-pids.log').read_text().splitlines();print('demo launcher recorded',len(demo),'app starts; custom-window and baseline checks also recorded remote quits in their logs')
parts=[(o/'probes'/s).is_file() for s in ['review_i_app.rs','review_i_demo_semantics.rs','review_i_holes_from_planes.rs','review_i_more.rs','review_i_up_to_next.rs','review_i_up_to_next_drills.rs','guard_injected.rs']]
assert all(parts)
assert not active
