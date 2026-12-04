from pathlib import Path
import os,shutil
w=Path.cwd(); o=Path(os.environ['O']); p=o/'probes3/replay'; h=o/'probes3/i3harness'; a=h/'app'; src=a/'src'
h.mkdir(exist_ok=True); a.mkdir(exist_ok=True)
for x in w.iterdir():
    if x.name not in ['app','.git'] and not (h/x.name).exists(): (h/x.name).symlink_to(x)
for x in (w/'app').iterdir():
    if x.name!='src' and not (a/x.name).exists(): (a/x.name).symlink_to(x)
shutil.copytree(w/'app/src',src,dirs_exist_ok=True)
main=(src/'main.rs').read_text().replace('//!','//')
(src/'harness.rs').write_text(main)
for target,name,inside in [('edge_edit/tests.rs','edges2.rs',False),('delete_question.rs','question2.rs',True),('finish/face_sketch.rs','replace2.rs','face'),('patterns/tests.rs','repeats2.rs',False),('commands/picking/tests.rs','picks2.rs',False)]:
    if not (p/name).is_file():continue
    f=src/target;s=f.read_text(); snippet='\ninclude!(concat!(env!("I2_PROBES"),"/'+name+'"));\n'
    if inside=='face':
        split=s.index('\n}\n\n#[cfg(test)]\n#[test]',s.index('mod tests {'));f.write_text(s[:split]+snippet+s[split:])
    else: f.write_text((s[:s.rindex('}')]+snippet+'}\n') if inside else (s+snippet))
entry='include!(concat!(env!("I2_PROBES"),"/../i3harness/app/src/harness.rs"));\n'
(w/'app/tests/i3_app.rs').write_text(entry);(p/'i3_app.rs').write_text(entry)

