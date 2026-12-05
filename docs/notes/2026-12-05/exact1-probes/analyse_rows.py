# Q3 and Q5 tables from rows.txt: per sketch the largest residual of its stored pose; per kind of
# relation the largest; decades 1e-16..1e-6; equalities stored as two numbers.
import sys, math, collections
rows = list(dict.fromkeys(l.rstrip('\n') for l in open(sys.argv[1]) if l.startswith(('ROW\t', 'SKETCH\t'))))
rows = [l.split('\t') for l in rows]
seen=set(); eqs=[]
for l in open(sys.argv[1]):
    pass
rows += [l.rstrip('\n').split('\t') for l in open(sys.argv[1]) if l.startswith('EQ\t') and '/copy/' in l and 'lever-changed' in l and False]
rows += [l.rstrip('\n').split('\t') for l in open(sys.argv[1]) if l.startswith('EQ\t')]
lever = lambda f: 'reviewU' in f
def decade(x):
    if x == 0: return 'exact 0'
    e = math.floor(math.log10(x))
    if e < -16: return '<1e-16'
    if e >= -6: return '>=1e-6'
    return f'[1e{e},1e{e+1})'
order = ['exact 0', '<1e-16'] + [f'[1e{e},1e{e+1})' for e in range(-16, -6)] + ['>=1e-6']
for scope, keep in [('corpus (89 tracked files)', lambda f: not lever(f) and 'lever-changed' not in f or ('lever-changed' in f and '/copy/' in f and False)), ]:
    pass
def run(title, keep):
    sk = {}; kinds = collections.defaultdict(float); kinds_n = collections.Counter(); worst_by = {}
    for r in rows:
        if r[0] == 'SKETCH' and keep(r[1]): sk[(r[1], r[2])] = (0.0, None, r[3])
    for r in rows:
        if r[0] != 'ROW' or not keep(r[1]): continue
        key = (r[1], r[2]); off = float(r[7]); kind = r[5] if r[5] != 'implicit' else 'implicit(arc end on circle)'
        if r[5].startswith('Fix') and int(r[4]) > 4000000000: kind = 'Fix(held part point)'
        kinds[kind] = max(kinds[kind], off); kinds_n[kind] += 1
        if off > sk[key][0]: sk[key] = (off, kind, sk[key][2])
    print(f'## {title}: {len(set(k[0] for k in sk))} files, {len(sk)} sketches')
    hist = collections.Counter(decade(v[0]) for v in sk.values())
    print('largest residual per sketch, by decade: ' + '; '.join(f'{d}: {hist[d]}' for d in order if hist[d]))
    print('by kind of relation (rows, largest residual):')
    for k in sorted(kinds, key=lambda k: -kinds[k]): print(f'  {k}: {kinds_n[k]} rows, largest {kinds[k]:.2e}')
    print('worst sketches:')
    for (f, i), (off, kind, name) in sorted(sk.items(), key=lambda kv: -kv[1][0])[:12]:
        print(f'  {off:.2e} {kind} {f.split("/copy/")[-1].split("scratchpad/")[-1]} item {i} {name}')
    eq = collections.defaultdict(lambda: [0, 0, 0.0])
    for r in rows:
        if r[0] != 'EQ' or not keep(r[1]): continue
        e = eq[r[3]]; e[0] += 1
        if r[5] == 'two-numbers': e[1] += 1; e[2] = max(e[2], float(r[4]))
    print('equalities (relation: rows, stored as two different numbers, largest gap):')
    tot = [0, 0]
    for k in sorted(eq): print(f'  {k}: {eq[k][0]}, two numbers {eq[k][1]}, largest gap {eq[k][2]:.2e}'); tot[0] += eq[k][0]; tot[1] += eq[k][1]
    print(f'  all: {tot[0]} equalities, {tot[1]} stored as two different numbers')
    print()
run('tracked corpus', lambda f: 'reviewU' not in f)
run("reviewer U's ten lever files", lambda f: 'reviewU' in f)
