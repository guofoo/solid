#!/usr/bin/env python3
"""Compare cmp/<doc>/p with cmp/<doc>/m: every dumped tree (ids stripped, the build's folder
spelled the same), the saved bytes, and list the volume lines that differ."""
import json, re, sys
from pathlib import Path
S = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewBG/cmp')
docs = sys.argv[1:] or sorted(p.name for p in S.iterdir())
tot = {'docs': 0, 'same_trees': 0, 'diff_trees': 0, 'saved_same': 0, 'saved_diff': 0, 'nosave': 0, 'failed': 0}
for n in docs:
    p, m = S / n / 'p', S / n / 'm'
    if not (p / 'result.json').exists() or not (m / 'result.json').exists():
        print(f'{n}: incomplete'); continue
    tot['docs'] += 1
    rp, rm = json.loads((p / 'result.json').read_text()), json.loads((m / 'result.json').read_text())
    if not rp['ok'] or not rm['ok']:
        tot['failed'] += 1
        print(f'{n}: FAILED p={rp.get("error")} m={rm.get("error")}')
    norm = lambda t, b: re.sub(r'#[0-9a-f]+ ', '', t).replace(f'/{n}/{b}/', f'/{n}/X/')
    files = sorted({f.name for f in p.glob('*.txt')} | {f.name for f in m.glob('*.txt')})
    diffs = []
    for f in files:
        a = norm((p / f).read_text(), 'p') if (p / f).exists() else None
        b = norm((m / f).read_text(), 'm') if (m / f).exists() else None
        if a != b:
            diffs.append(f)
            if a is None or b is None:
                print(f'  {n}/{f}: only in {"m" if a is None else "p"}'); continue
            al, bl = a.splitlines(), b.splitlines()
            import difflib
            for l in difflib.unified_diff(bl, al, 'main', 'port', n=0, lineterm=''):
                if l.startswith(('---', '+++', '@@')): continue
                print(f'  {n}/{f}: {l.strip()[:220]}')
    if diffs: tot['diff_trees'] += 1
    else: tot['same_trees'] += 1
    sp, sm = p / 'saved.solid', m / 'saved.solid'
    if sp.exists() and sm.exists():
        if sp.read_bytes() == sm.read_bytes(): tot['saved_same'] += 1; st = 'saved same bytes (%d)' % len(sp.read_bytes())
        else: tot['saved_diff'] += 1; st = 'SAVED BYTES DIFFER'
    else:
        tot['nosave'] += 1; st = 'no save'
    print(f'{n}: rows={len(rp.get("rows") or [])} edit={rp.get("edit")} trees {"differ in " + ",".join(diffs) if diffs else "same"}; {st}')
print(tot)
