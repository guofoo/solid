from pathlib import Path
import os,subprocess,shutil,sys
o=Path(os.environ['O']);root=Path.cwd();env={**os.environ,'TMPDIR':str(o/'demo-tmp'),'REVIEW_BIN':str(root/'target/release/solid'),'MAKEPAD_HIDE_WINDOWS':'1'}
(o/'demo-tmp').mkdir(exist_ok=True)
def layout(name):
    d=o/name;(d/'demos/lib').mkdir(parents=True,exist_ok=True)
    for n in ['tools','docs','samples','crates','app']:
        p=d/n
        if not p.exists():p.symlink_to(root/n)
    (d/'demos/lib/gate.sh').symlink_to(root/'demos/lib/gate.sh')
    return d
if sys.argv[1]=='prologue':
    d=layout('gate-contract')
    for f in sorted(Path('demos').glob('*.sh')):
        subprocess.run(['/bin/sh','-n',f],check=True)
        s=f.read_text().splitlines(True);i=next(i for i,l in enumerate(s) if 'demos/lib/gate.sh' in l)
        script=d/'demos'/f.name;script.write_text(''.join(s[:i+1])+'''
[ "$#" = 1 ] || exit 3
touch "$1/frame.png" "$1/app.log" || exit 4
echo "$1" > "$TRACE_OUTPUT"
exit "${PROBE_EXIT:-0}"
''')
        e={**env,'TRACE_OUTPUT':str(o/'last-gate-place')}
        for expected in [0,1]:
            r=subprocess.run(['/bin/sh',script],env={**e,'PROBE_EXIT':str(expected)},capture_output=True,text=True)
            folder=Path((o/'last-gate-place').read_text().strip())
            assert r.returncode==expected and folder.exists()==bool(expected),(f,r,folder)
            if expected:assert (folder/'frame.png').exists() and (folder/'app.log').exists()
        explicit=d/'explicit';explicit.mkdir(exist_ok=True);subprocess.run(['/bin/sh',script,explicit],env=e,check=True)
        assert (explicit/'frame.png').is_file();print(f.name,'pass',flush=True)
else:
    d=layout('gate-full')
    bin=d/'target/release';bin.mkdir(parents=True)
    proxy=bin/'solid'
    proxy.write_text("""#!/bin/sh
[ "$#" -eq 2 ] && [ "$1" = --remote ] && [ -n "$2" ] && [ "$MAKEPAD_HIDE_WINDOWS" = 1 ] || exit 65
case "$2" in "$O"/*) ;; *) exit 65 ;; esac
case "${SOLID_DATA_DIR:-}" in "$O"/*) ;; *) SOLID_DATA_DIR="$SOLID_DEMO_OWN_FOLDER/review-data";; esac
case "${SOLID_LOCK_DIR:-}" in "$O"/*) ;; *) SOLID_LOCK_DIR="$SOLID_DEMO_OWN_FOLDER/review-locks";; esac
export SOLID_DATA_DIR SOLID_LOCK_DIR
echo "$$ $2" >> "$O/demo-pids.log"
exec "$REVIEW_BIN" "$@"
""");proxy.chmod(0o755)
    (bin/'solid-remote').symlink_to(root/'target/release/solid-remote')
    for v in [25,30,31,33,12,14,15,17,20,22,23,24,28,32,34]:
        f=Path(f'demos/v0.{v}.sh');script=d/'demos'/f.name;script.symlink_to(root/f)
        with (o/f'gate-{v}.log').open('w') as log:
            r=subprocess.run(['/bin/sh',script],env=env,stdout=log,stderr=log)
        print(f.name,r.returncode,flush=True)
