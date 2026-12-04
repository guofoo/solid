from pathlib import Path
import os,subprocess
p=Path(os.environ['O'])/'probes3'
exec(compile((p/'guards.py').read_text().split('for tag,folder in files.items()')[0],'shared guard compiler','exec'))
# A valid Cargo member uses a build-generated/library source at a path shared with the workspace.
member=root/'another-package';member.mkdir();(member/'Cargo.toml').write_text('[package]\nname="another-package"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="../shared-source/lib.rs"\n');(root/'shared-source').mkdir();(root/'shared-source/lib.rs').write_text('pub fn item() {}\n')
manifest=root/'Cargo.toml';orig=manifest.read_text();line=next(s for s in orig.splitlines() if s.startswith('members'));full=line[:-1]+', "another-package"]'
for kind,form in [('single-line',full),('multiple-lines',full.replace(' = [',' = [\n    ').replace(', ', ',\n    '))]:
 manifest.write_text(orig.replace(line,form));res=subprocess.run([str(sandbox/'guards'),'clocks::'+names['clocks'],'--exact'],cwd=root,env=env,capture_output=True,text=True)
 print(kind,'guard',res.returncode,'missing member', 'member another-package was not read' in res.stdout+res.stderr,flush=True)
