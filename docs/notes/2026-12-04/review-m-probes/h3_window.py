import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
D = OUT/(os.environ.get('DOCS', 'h3/docs'))
for n in sys.argv[1:] or ['T1', 'T3', 'F', 'E', 'H', 'G', 'D2']:
    path = WORK/f'h3w-{n}.solid'; shutil.copy(D/f'{n}.solid', path)
    with opened(path, f'h3w-{n}') as w:
        w.settled()
        rows = [b for b in w.buttons() if re.match(r'(Hole|Linear|Circular|Mirror)', b) and b not in ('Hole', 'Linear Pattern', 'Circular Pattern', 'Mirror')]
        last = rows[-1]; w.pressp(re.sub(r' \(.*', '', last))
        try: v = w.exact()
        except Exception as e: v = 'no exact volume: ' + str(w.texts('volume'))
        print(f'WIN {n}: rows {rows} | status {w.status()!r} | volume {v}', flush=True)
        w.press('Iso'); w.rc('grab', f'out={WORK}/h3w-{n}.png')
