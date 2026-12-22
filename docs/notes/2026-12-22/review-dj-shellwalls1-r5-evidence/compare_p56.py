import sys, re

def load(path):
    rows = {}
    for line in open(path):
        line = line.strip()
        m = re.match(r'^((?:SWEEP|ORD5|S6[A-C]|FINDING_).*? en=\w+) (.*)$', line)
        if m:
            rows[m.group(1)] = m.group(2)
    return rows

def parse(val):
    if val.startswith('REFUSED'):
        return None
    d = {}
    for k, v in re.findall(r'(\w+)=(\S+)', val):
        d[k] = v
    return d

a = load(sys.argv[1]) # main
b = load(sys.argv[2]) # trial

for prefix in ['SWEEP', 'ORD5']:
    keys = [k for k in sorted(a) if k.startswith(prefix + ' ')]
    same = coarser = finer = refdiff = 0
    print(f'=== {prefix} ({len(keys)} rows) ===')
    for k in keys:
        if k not in b:
            print('MISSING in trial:', k)
            continue
        fa, fb = parse(a[k]), parse(b[k])
        if (fa is None) != (fb is None):
            refdiff += 1
            print('REFDIFF', k, '| main:', a[k], '| trial:', b[k])
            continue
        if fa is None:
            same += 1
            continue
        diffs = []
        is_coarser = False
        for s in ['Vs', 'As', 'Cs']:
            x, y = float(fa[s]), float(fb[s])
            if y > x:
                diffs.append(f'{s} {x:g}->{y:g}')
                is_coarser = True
            elif y < x:
                diffs.append(f'{s} {x:g}->{y:g}(finer)')
        if fa['exact'] != fb['exact']:
            diffs.append(f"exact {fa['exact']}->{fb['exact']}")
        if is_coarser:
            coarser += 1
            extra = ''
            hm = re.search(r'hand=([0-9.eE+-]+)', k)
            if hm:
                hand = float(hm.group(1))
                vraw_m = float(fa['Vraw'])
                vw_m = float(fa['Vw'])
                vs_m = float(fa['Vs'])
                ve_m = float(fa['Ve'])
                ve_t = float(fb['Ve'])
                err_m = abs(vraw_m - hand)
                werr_m = abs(vw_m - hand)
                ok_last = werr_m <= vs_m + 1e-9
                extra = f' | main_Ve={ve_m:.3e} trial_Ve={ve_t:.3e} main_Vraw_miss={err_m:.3e} main_Vw={vw_m} hand={hand:.6f} main_right_to_last={ok_last} (werr={werr_m:.3e} vs step={vs_m:g})'
            print(f'COARSER {k}: {", ".join(diffs)}{extra}')
        elif diffs:
            finer += 1
            print(f'FINER   {k}: {", ".join(diffs)}')
        else:
            same += 1
    print(f'TOTAL {prefix}: rows={len(keys)} same={same} coarser={coarser} finer={finer} refdiff={refdiff}\n')

print('=== STEP 6 & FINDINGS (main vs trial) ===')
for k in sorted(a):
    if k.startswith('S6') or k.startswith('FINDING_'):
        print(f'{k}')
        print(f'  MAIN : {a[k]}')
        print(f'  TRIAL: {b.get(k, "MISSING")}')
