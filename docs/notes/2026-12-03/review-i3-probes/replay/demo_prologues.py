from pathlib import Path
import os,subprocess
repo=Path.cwd();w=Path(os.environ['REVIEW_PLACE']);(w/'demos/lib').mkdir(parents=True);(w/'tools/gate').mkdir(parents=True)
(w/'demos/lib/gate.sh').write_bytes((repo/'demos/lib/gate.sh').read_bytes());(w/'tools/gate/hang-seconds').write_bytes((repo/'tools/gate/hang-seconds').read_bytes())
budget=int((repo/'tools/gate/hang-seconds').read_text())
for script in sorted((repo/'demos').glob('*.sh')):
    subprocess.run(['sh','-n',str(script)],check=True)
    pre=script.read_text().splitlines(True);end=next(i for i,v in enumerate(pre) if 'demos/lib/gate.sh' in v)
    target=w/'demos'/script.name;target.write_text(''.join(pre[:end+1])+"""
[ "$#" = 1 ] || exit 4
echo frame > "$1/frame"
echo "$1" > "$TRACE"
if [ "$OUTCOME" != good ]; then echo interrupted; exit 0; fi
demo_passed
""")
    env=dict(os.environ,TRACE=str(w/'trace'),OUTCOME='good');p=subprocess.run(['sh',str(target)],cwd=w,env=env,capture_output=True,text=True,timeout=budget)
    location=Path((w/'trace').read_text().strip());assert p.returncode==0 and p.stdout.splitlines()[-1]=='PASS '+target.stem and not location.exists(),(script,p)
    p=subprocess.run(['sh',str(target)],cwd=w,env=dict(env,OUTCOME='stopped'),capture_output=True,text=True,timeout=budget)
    location=Path((w/'trace').read_text().strip());assert p.returncode!=0 and (location/'frame').is_file(),(script,p)
    explicit=w/('explicit-'+target.stem);explicit.mkdir();p=subprocess.run(['sh',str(target),str(explicit)],cwd=w,env=env,capture_output=True,text=True,timeout=budget)
    assert p.returncode==0 and (explicit/'frame').is_file(),(script,p)
    print(script.name,'syntax, recursive success cleanup, premature zero-exit evidence, explicit retention: pass')

