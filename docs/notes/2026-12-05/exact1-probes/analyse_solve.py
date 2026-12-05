# Q4: SOLVE file id tol converged iterations residual tol_abs moved rmove stored_worst worst dof dof0
import sys, math, collections
rows = list(dict.fromkeys(l.rstrip('\n') for l in open(sys.argv[1]) if l.startswith('SOLVE\t')))
rows = [r.split('\t') for r in rows]
def dec(x):
    if x == 0: return '0'
    e = math.floor(math.log10(x)); return f'1e{e}'
for title, keep in [('tracked corpus', lambda f: 'reviewU' not in f), ("reviewer U's ten", lambda f: 'reviewU' in f)]:
    print(f'## {title}')
    by = collections.defaultdict(list)
    for r in rows:
        if keep(r[1]): by[r[3]].append(r)
    for tol in ['adapter', '1e-11', '1e-12', '1e-13', '1e-14', '1e-15', '1e-16', '0e0']:
        rs = by.get(tol, [])
        if not rs: continue
        conv = sum(r[4] == 'true' for r in rs); iters = sum(int(r[5]) for r in rs)
        moved = [float(r[8]) for r in rs]; rmoved = [float(r[9]) for r in rs]
        worse = sum(float(r[11]) > float(r[10]) * 1.000001 + 1e-15 for r in rs)
        over = sum(float(r[11]) > 1e-6 for r in rs)
        dofch = sum(r[12] != r[13] for r in rs)
        jumps = sum(m > 1e-6 for m in moved)
        worst_after = collections.Counter(dec(float(r[11])) for r in rs)
        mv = collections.Counter(dec(m) for m in moved)
        print(f'tol {tol}: {len(rs)} sketches, converged {conv}, iterations {iters} in all (max {max(int(r[5]) for r in rs)}), '
              f'largest move {max(moved):.2e} (radius {max(rmoved):.2e}), moved >1e-6: {jumps}, residual worse than stored: {worse}, over 1e-6: {over}, dof changed: {dofch}')
        print('   largest row residual after, by decade: ' + ', '.join(f'{k}: {v}' for k, v in sorted(worst_after.items(), key=lambda kv: (kv[0] != '0', float(kv[0]) if kv[0] != '0' else 0))))
        print('   largest move, by decade: ' + ', '.join(f'{k}: {v}' for k, v in sorted(mv.items(), key=lambda kv: (kv[0] != '0', float(kv[0]) if kv[0] != '0' else 0))))
    bad = [r for r in by.get('0e0', []) if float(r[11]) > float(r[10]) * 1.000001 + 1e-15 or float(r[8]) > 1e-6]
    for r in bad[:12]: print('   worse or jumped at 0:', r[1].split('/copy/')[-1].split('scratchpad/')[-1], 'item', r[2], 'stored', r[10], 'after', r[11], 'moved', r[8], 'iters', r[5])
    print()
