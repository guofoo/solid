"""Review DV: each probe row against its hand figures. usage: judge_dv.py <outdir> > table"""
import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cases_dv import hand

out = sys.argv[1]
rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(out, 'rows.tsv'))]
head, rows = rows[0], rows[1:]
print('\t'.join(['name', 'wall', 'route', 'writtenV', 'handV', 'stepV', 'missV_steps', 'writtenA', 'handA', 'stepA',
                 'missA_steps', 'verdict', 'triV-handV', 'stockV-hand', 'corners_nearest_mm', 'cpu_s', 'note']))
for r in rows:
    d = dict(zip(head, r + [''] * (len(head) - len(r))))
    name, t = d['name'], float(d['wall'])
    try:
        f, pts = hand(name, t)
    except Exception as e:
        print(name, t, 'no hand', e, sep='\t')
        continue
    route = d['route']
    stock = ''
    if d['stockV'] and not d['stockV'].startswith('ERR'):
        stock = '%.6g' % (float(d['stockV']) - f['stockV'])
    if route not in ('exact', 'triangles'):
        print('\t'.join([name, d['wall'], route, '', '%.6f' % f['V'], '', '', '', '%.6f' % f['A'], '', '', route, '', stock, '',
                         d['cpu_s'], d['note']]))
        continue
    sv, sa = float(d['stepV']), float(d['stepA'])
    if d['writtenV'] == 'withheld' or d['writtenA'] == 'withheld':
        mv = ma = float('nan')
        verdict = 'withheld'
    else:
        wv, wa = float(d['writtenV']), float(d['writtenA'])
        mv, ma = (wv - f['V']) / sv, (wa - f['A']) / sa
        within = abs(wv - f['V']) <= sv + 1e-9 and abs(wa - f['A']) <= sa + 1e-9
        verdict = ('within' if within else 'OUTSIDE')
    tri = '%.3g' % (float(d['triV']) - f['V']) if d['triV'] else ''
    near = []
    vf = os.path.join(out, '%s_%s.v' % (name, d['wall']))
    if pts and os.path.exists(vf):
        vs = [tuple(map(float, l.split())) for l in open(vf)]
        for p in pts:
            if p is None:
                continue
            near.append(min(math.dist(p, v) for v in vs))
    print('\t'.join([name, d['wall'], route, d['writtenV'], '%.6f' % f['V'], d['stepV'], '%.2f' % mv, d['writtenA'],
                     '%.6f' % f['A'], d['stepA'], '%.2f' % ma, verdict, tri, stock,
                     ','.join('%.2g' % x for x in near), d['cpu_s'], d['note']]))
