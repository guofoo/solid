import sys, re
def load(p):
    S, E = {}, {}
    for line in open(p):
        parts = line.split(' ')
        if parts[0] == 'S':
            S[(parts[1], parts[2])] = line.strip()
        elif parts[0] == 'E':
            tag, path, s, cid, sign = parts[1:6]
            key = (path, s, cid, sign)
            m = re.search(r' (OK|ERR) ', line)
            kind = m.group(1)
            rest = line[m.end():].strip()
            cpu = float(re.search(r'cpu=([0-9.]+)', line).group(1))
            if kind == 'OK':
                st = rest.split(' ')[0]
                pts = {}
                for tok in rest.split(' ')[2:]:
                    i, x, y = tok.split(':'); pts[i] = (float(x), float(y))
                E[key] = (tag, 'OK', st, pts, cpu, line[:160])
            else:
                E[key] = (tag, 'ERR', re.sub(r'cpu=[0-9.]+ ', '', rest), None, cpu, line[:160])
    return S, E
So, Eo = load(sys.argv[1]); Sn, En = load(sys.argv[2])
diffstate = [k for k in Sn if k in So and So[k].split(' ',3)[3] != Sn[k].split(' ',3)[3]]
print("sketch state differs:", len(diffstate))
for k in diffstate[:20]: print("  OLD", So[k].split(' ',3)[3], "\n  NEW", Sn[k].split(' ',3)[3], k)
counts = {}
cpu_old = cpu_new = 0
for k, n in En.items():
    o = Eo.get(k)
    if not o: counts['missing-old'] = counts.get('missing-old',0)+1; continue
    cpu_old += o[4]; cpu_new += n[4]
    tag = n[0]
    if o[1] == 'OK' and n[1] == 'OK':
        dmax = max((abs(o[3][i][0]-n[3][i][0]) + abs(o[3][i][1]-n[3][i][1]) for i in n[3] if i in o[3]), default=0)
        cat = 'same' if dmax <= 1e-9 else 'moved'
        if cat == 'moved':
            print(f"MOVED {tag} {dmax:.3e} {k[0].split('/')[-1]} s{k[1]} c{k[2]} x{k[3]} | old {o[2]} new {n[2]}")
            # which points moved
            mv = [(i, o[3][i], n[3][i]) for i in n[3] if i in o[3] and abs(o[3][i][0]-n[3][i][0]) + abs(o[3][i][1]-n[3][i][1]) > 1e-9]
            print("    ", ' '.join(f"{i}:{a[0]:.4f},{a[1]:.4f}->{b[0]:.4f},{b[1]:.4f}" for i,a,b in mv[:8]))
    elif o[1] != n[1]:
        cat = f'{o[1]}->{n[1]}'
        print(f"{cat} {tag} {k[0].split('/')[-1]} s{k[1]} c{k[2]} x{k[3]} | old: {o[2] if o[1]=='ERR' else o[2]} | new: {n[2]}")
    else:
        cat = 'both-err' if o[2] == n[2] else 'both-err-diff-msg'
    counts[(tag, cat)] = counts.get((tag, cat), 0) + 1
print(counts)
print(f"cpu old {cpu_old:.2f} new {cpu_new:.2f}")
