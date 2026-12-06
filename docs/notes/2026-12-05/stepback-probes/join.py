"""stepback: one table: body (display worker, final) | file (independent oracle) | read back (from_step, display worker, final)."""
import json, sys
S = '/private/tmp/claude-501/s/283008210176/scratchpad/stepback'
rust = [l.rstrip('\n').split('\t') for l in open(f'{S}/stepback-rust.tsv')][1:]
ex = {}
for l in open(f'{S}/exports/exports.tsv'):
    f = l.rstrip('\n').split('\t')
    try: oracle = json.loads(f[3])
    except Exception: oracle = f[3]
    try: oracle2 = json.loads(f[5])
    except Exception: oracle2 = f[5]
    ex[f[0]] = (f[1], f[2].strip(), oracle, f[4], oracle2)
tags = sorted({r[0] for r in rust})
print('| part | body (worker, final) | file (oracle) | read back (worker, final) | read-back − body | 2nd gen file − 1st | faces body/file/back | export |')
print('|---|---|---|---|---|---|---|---|')
for t in tags:
    bodies = [r for r in rust if r[0] == t and r[1] == 'body']
    backs = [r for r in rust if r[0] == t and r[1] == 'step']
    st, msg, oracle, st2, oracle2 = ex[t]
    bv = sum(float(r[3]) for r in bodies if not r[3].startswith('ERR') and r[6] == 'exact')
    bf = '+'.join(r[5] for r in bodies if r[6] == 'exact')
    ov = sum(s['volume'] for s in oracle) if isinstance(oracle, list) else float('nan')
    of = '+'.join(str(s['faces']) for s in oracle) if isinstance(oracle, list) else '-'
    o2 = sum(s['volume'] for s in oracle2) if isinstance(oracle2, list) else float('nan')
    rv = sum(float(r[3]) for r in backs if not r[3].startswith(('ERR', 'REFUSED', '-')))
    rf = '+'.join(r[5] for r in backs)
    marks = ','.join(sorted({r[6] for r in backs}))
    approx = [f"{r[2]} {r[6]}" for r in bodies if r[6] != 'exact']
    print(f'| {t} | {bv:.6f} | {ov:.6f} | {rv:.6f} ({marks}) | {rv-bv:+.6f} | {o2-ov:+.6f} | {bf}/{of}/{rf} | exit {st}{"; not exact, left out: " + "; ".join(approx) if approx else ""} |')
