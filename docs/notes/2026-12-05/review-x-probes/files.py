# Review X step 6: every tracked .solid with a Circular Pattern, opened on this build (PROBE_ROOT/TAG):
# the pattern row's exact volume, its Axis field, and the bytes after a Save with no edit.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from lib import *
from special import fields
import hashlib, subprocess as sp
REPO = Path('/Users/edwardtan/git/solid-new/.worktrees/reviewA')
files = sp.run(['git', 'ls-files', '*.solid'], cwd=REPO, capture_output=True, text=True).stdout.split()
out = open(OUT/'files.tsv', 'w')
for f in files:
    d = json.loads((REPO/f).read_text())
    rows = [i['name'] for i in d['items'] if 'circular' in (i.get('pattern') or {}).get('type', '')]
    if not rows: continue
    tag = 'f-' + f.replace('/', '_')[:-6]
    p = WORK/(tag+'.solid'); shutil.copy(REPO/f, p)
    orig = hashlib.sha256(p.read_bytes()).hexdigest()[:12]
    res = dict(file=f, row=rows[0])
    try:
        with opened(p, tag) as w:
            w.expect(f'button "{rows[0]}')
            res['label'] = w.pressp(rows[0])
            try: res['volume'] = w.exact()
            except AssertionError as e: res['volume'] = 'NO EXACT: ' + (w.volume() or '-')
            res['status'] = (w.status() or '')[:160]
            fl = fields(w.ui()); res['axis'] = fl[1][1] if len(fl) > 1 else ''
            w.key('KeyS', 'logo=1'); w.until('saved', lambda: 'Saved' in w.ui())
            res['bytes'] = hashlib.sha256(p.read_bytes()).hexdigest()[:12]
            res['same_as_file'] = res['bytes'] == orig
            shutil.copy(p, OUT/'saved'/(tag+'.solid')) if (OUT/'saved').mkdir(exist_ok=True) is None else None
    except Exception as e:
        res['error'] = repr(e)[:300]
    print(json.dumps(res), flush=True); out.write(json.dumps(res)+'\n'); out.flush()
