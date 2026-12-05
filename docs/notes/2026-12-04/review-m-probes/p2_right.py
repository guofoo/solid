import sys, json, re, shutil, math, subprocess
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
path = WORK/'bracket.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/bracket.solid', path)
with opened(path, 'bracket') as w:
    w.settled(); print('opened', w.status())
    for r in ['Extrude 1', 'Union 1', 'Mirror 1', 'Chamfer 1', 'Hole 1', 'Cut 1', 'Fillet 1']:
        w.pressp(r); print('row', r, w.exact(r), w.texts('centre')[:1], flush=True)
env = {**os.environ, 'SOLID_DATA_DIR': str(OUT/'data/cli'), 'SOLID_LOCK_DIR': str(OUT/'locks/cli')}
step = WORK/'bracket.step'
r = subprocess.run([str(APP), '--export-step', str(step), str(path)], capture_output=True, text=True, timeout=HANG, env=env)
print('export', r.returncode, r.stdout.strip(), r.stderr.strip()[:300], flush=True)
with opened(step, 'bracket-step') as w:
    w.until('imported', lambda: 'Imported' in (w.status() or '')); print('imported', w.status())
    w.press('bracket'); print('step volume', w.exact('step volume'), w.texts('centre')[:1], flush=True)
