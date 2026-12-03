from pathlib import Path
import json,re,sys,os,subprocess
o=Path(os.environ['O'])
src=Path('app/src/tests/temp_places.rs').read_text()
lines=[json.loads(s) for s in re.findall(r'^\s*("(?:[^"\\]|\\.)*"),$', src.split('for line in [',1)[1].split('] {',1)[0],re.M)]
extras=['let dir = std::path::Path::new("/var/tmp/probe");','use std :: env :: temp_dir as system_temporary;', 'let name = concat!("/", "tmp", "/probe");','let safe = 1; // std::env::temp_dir() is prohibited']
alllines=lines+extras
# Guard scans the source. A macro holds otherwise unrelated recipe fragments without executing them.
s='macro_rules! guard_probe { () => {{\n'+'\n'.join(alllines)+'\n}}; }\n'
(o/'probes/guard_injected.rs').write_text(s)
dirs=[Path('app/tests'),*[p/'tests' for p in Path('crates').iterdir() if p.is_dir()]]
made=[];files=[]
try:
    for d in dirs:
        if not d.exists(): d.mkdir();made.append(d)
        p=d/'review_i_guard.rs';assert not p.exists();p.write_text(s);files.append(p)
    r=subprocess.run(['cargo','test','--offline','--release','-p','solid','--bin','solid','tests::temp_places::no_test_names_a_place_in_the_temporary_directory_itself','--','--exact'],capture_output=True,text=True)
    (o/'guard.log').write_text(r.stdout+r.stderr)
    for p in files:
        caught={int(n) for n in re.findall(re.escape(str(p))+r':(\d+):',r.stdout+r.stderr)}
        print(p,len(lines),'listed',sorted(n-1 for n in caught if n<=len(lines)+1),'extras',[(x,(len(lines)+2+i) in caught) for i,x in enumerate(extras)])
finally:
    for p in files: p.unlink()
    for d in made: d.rmdir()
