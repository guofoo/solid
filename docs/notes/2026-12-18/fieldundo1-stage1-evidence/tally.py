import sys, collections
rows = [l.rstrip('\n').split('\t') for l in open(sys.argv[1]) if l.strip()]
c = collections.Counter(r[13] for r in rows if r[0] == 'window')
print('window cells', sum(c.values()), dict(c))
by = collections.defaultdict(collections.Counter)
for r in rows:
    by[(r[1], r[2])][r[13]] += 1
for k, v in sorted(by.items()):
    print(k, dict(v))
