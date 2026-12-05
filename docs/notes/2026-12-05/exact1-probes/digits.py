# Q6: for each file, the numbers that change between the saved document (stored pose) and the saved
# document with the tight pose: how many, the largest change, and at which decimal they first differ.
import json, sys, glob, math, collections, os
def walk(a, b, out, path=''):
    if isinstance(a, dict):
        for k in a: walk(a[k], b.get(k) if isinstance(b, dict) else None, out, path + '/' + k)
    elif isinstance(a, list):
        for i, x in enumerate(a): walk(x, b[i] if isinstance(b, list) and i < len(b) else None, out, path + f'[{i}]')
    elif isinstance(a, float) and isinstance(b, (int, float)) and a != b:
        out.append((path, a, b))
d = sys.argv[1]
hist = collections.Counter(); files = 0; tot = 0; big = []
for before in sorted(glob.glob(d + '/*.before')):
    after = before[:-7] + '.after'
    A, B = json.load(open(before)), json.load(open(after))
    out = []; walk(A, B, out)
    if not out: continue
    files += 1; tot += len(out)
    m = max(abs(a - b) for _, a, b in out)
    for _, a, b in out: hist[f'1e{math.floor(math.log10(abs(a-b)))}'] += 1
    name = os.path.basename(before)[:-7].split('__copy__')[-1].replace('__', '/')
    big.append((m, name, len(out)))
print(f'{files} files change, {tot} numbers in all; changes by size: ' + ', '.join(f'{k}: {v}' for k, v in sorted(hist.items(), key=lambda kv: int(kv[0][2:]))))
for m, n, c in sorted(big, reverse=True)[:15]: print(f'  {m:.2e} largest of {c} numbers: {n}')
