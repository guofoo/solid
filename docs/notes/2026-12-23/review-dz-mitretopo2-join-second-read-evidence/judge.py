import csv, sys
sys.path.insert(0, '.')
from hand import fig
def load(f): return list(csv.DictReader(open(f), delimiter='\t'))
T = load('rows-trial.tsv'); B = load('rows-base.tsv')
assert len(T) == len(B), (len(T), len(B))
key = lambda r: tuple(r[k] for k in ['table','shape','slope','wall','inset','length','width','height'])
print('rows', len(T))
tri = []; differ = []; same = 0
cols = ['result','exact','rawV','rawA','shownV','errV','shownA','errA','stepV','stepA','writtenV','writtenA','sentence']
for t, b in zip(T, B):
    assert key(t) == key(b)
    if t['exact'] == 'tri': tri.append(t)
    if any(t[c] != b[c] for c in cols): differ.append((t, b))
    else: same += 1
print('trial triangle rows:', [(r['table'], r['shape'], r['slope'], r['wall']) for r in tri])
print('bit-identical rows on both:', same)
for t, b in differ:
    print('DIFF', key(t), '| base', b['result'], b['exact'], b['writtenV'], b['writtenA'], b['sentence'][:60], '| trial', t['result'], t['exact'], t['writtenV'], t['writtenA'], t['sentence'][:60])
print()
def standard(r):
    return r['shape'] in ('Single', 'Draft') and float(r['inset']) == 0 and (r['length'], r['width'], r['height']) == ('20', '8', '12')
for name, rows in [('trial', T), ('base', B)]:
    print('==', name, ': Single/Draft rows with the standard boss, against my hand')
    for r in rows:
        if not standard(r) or float(r['slope']) <= 0: continue
        h = fig(r['shape'], float(r['slope']), float(r['wall']))
        if r['result'] != 'built':
            print('  %-9s %-6s s=%-6s t=%-5s REFUSED %s  hand %.4f %.4f' % (r['table'], r['shape'], r['slope'], r['wall'], r['sentence'][:70], *h)); continue
        rv, ra = float(r['rawV']), float(r['rawA'])
        sv, sa = float(r['stepV']), float(r['stepA'])
        wv = float(r['writtenV']) if r['writtenV'] != 'withheld' else float('nan')
        wa = float(r['writtenA']) if r['writtenA'] != 'withheld' else float('nan')
        mv = abs(wv - h[0]) / sv; ma = abs(wa - h[1]) / sa
        print('  %-9s %-6s s=%-6s t=%-5s %-5s raw-hand %.1e %.1e | wrote %s (%g) %s (%g) | off %.2f %.2f steps %s | shownA %s err %.3g' % (
            r['table'], r['shape'], r['slope'], r['wall'], r['exact'], rv - h[0], ra - h[1], r['writtenV'], sv, r['writtenA'], sa, mv, ma,
            'MISS' if (mv > 1 + 1e-9 or ma > 1 + 1e-9) else 'within', r['shownA'], float(r['errA'])))
