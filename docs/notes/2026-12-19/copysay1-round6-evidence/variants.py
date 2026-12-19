from run import *
for name in sys.argv[1:]:
 os.chdir(folder/name)
 assert run(name+'-build','cargo build --release --offline -p solid -p solid-remote-client'.split())==0
 assert run(name+'-measure','cargo test --release --offline -p solid-model --test measure_r6 -- --nocapture'.split())==0
 if run(name+'-ui',['python3',str(folder/'measure.py'),name]):print('check window probe',name,flush=True)
 run(name+'-261','cargo test --release --offline -p solid-model --test copykept -- bad_entries_leave --nocapture'.split())
