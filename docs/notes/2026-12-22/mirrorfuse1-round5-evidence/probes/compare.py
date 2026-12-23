#!/usr/bin/env python3 -I
"""Classify each cell of a tree's table against main's.

usage: compare.py main.tsv tree.tsv out-prefix [cross.tsv]
A cell is (config, reader, instance, state). Classes:
  AT     at hand
  MAIN   failed in main's words (the row failed and its sentence is main's for this
         cell, or main's missing-face sentence: "... is gone. ...")
  OTHER  failed otherwise (a refusal at make, or a sentence main does not give)
  ELSE   silently elsewhere (built, no word, not at hand; or no material at all)
  NA     the combination cannot be made on either tree (see reason)
LOST = main AT and the tree not AT.
"""
import sys, collections

def load(path):
    rows = {}
    for line in open(path):
        f = line.rstrip('\n').split('\t')
        if len(f) < 6 or f[3] == 'ref':
            continue
        key = tuple(f[:4])
        rows[key] = f
    return rows

def refs(path):
    out = {}
    for line in open(path):
        f = line.rstrip('\n').split('\t')
        if len(f) > 4 and f[3] == 'ref':
            out[tuple(f[:3])] = f
    return out

def cls(f, mainf):
    st = f[4]
    reason = f[7] if len(f) > 7 else ''
    if st == 'AT':
        return 'AT'
    if st in ('ELSE', 'NONE', 'BUILT_NOHAND'):
        return 'ELSE'
    if st == 'N/A':
        return 'NA'
    if st in ('FAIL', 'NO_MESH', 'MAKE_ERR', 'EDIT_REFUSED', 'SETUP_ERR', 'HISTORY_NONE', 'BASE_NO_MESH'):
        mreason = (mainf[7] if mainf is not None and len(mainf) > 7 else None)
        if st == 'MAKE_ERR':
            if mainf is not None and mainf[4] == 'MAKE_ERR' and mreason == reason:
                return 'MAIN'
            return 'OTHER'
        if mreason is not None and mreason == reason and mainf[4] in ('FAIL', 'NO_MESH'):
            return 'MAIN'
        if ' is gone. ' in reason:
            return 'MAIN'
        return 'OTHER'
    return 'OTHER'

def main():
    m = load(sys.argv[1])
    t = load(sys.argv[2])
    prefix = sys.argv[3]
    if len(sys.argv) > 4:
        # cells measured from the other tree's document where this tree could not make the row
        for k, f in load(sys.argv[4]).items():
            if k not in t or t[k][4] == 'MAKE_ERR_HERE':
                t[k] = f
    keys = sorted(set(m) | set(t))
    counts = collections.Counter()
    mcounts = collections.Counter()
    by_state = collections.defaultdict(collections.Counter)
    lost = []
    elsewhere = []
    other = []
    out = open(prefix + '-cells.tsv', 'w')
    out.write('config\treader\tinstance\tstate\tmain\ttree\tmain_place\ttree_place\thand\tmain_reason\ttree_reason\n')
    for k in keys:
        mf = m.get(k)
        tf = t.get(k)
        mc = cls(mf, mf) if mf else 'MISSING'
        tc = cls(tf, mf) if tf else 'MISSING'
        if tf and tf[4] == 'MAKE_ERR_HERE':
            tc = 'OTHER'
        counts[tc] += 1
        mcounts[mc] += 1
        by_state[k[3]][tc] += 1
        is_lost = mc == 'AT' and tc != 'AT'
        if is_lost:
            counts['LOST'] += 1
            lost.append(k)
        if tc == 'ELSE':
            elsewhere.append(k)
        if tc == 'OTHER':
            other.append(k)
        g = lambda f, i: (f[i] if f and len(f) > i else '')
        out.write('\t'.join(list(k) + [mc + ('' if not mf else ':' + mf[4]), tc + ('' if not tf else ':' + tf[4]) + (' LOST' if is_lost else ''),
                                      g(mf, 5), g(tf, 5), g(tf, 6) or g(mf, 6), g(mf, 7), g(tf, 7)]) + '\n')
    out.close()
    with open(prefix + '-counts.txt', 'w') as o:
        o.write('cells %d\n' % len(keys))
        o.write('main:  ' + '  '.join('%s %d' % (c, mcounts[c]) for c in ['AT', 'MAIN', 'OTHER', 'ELSE', 'NA', 'MISSING']) + '\n')
        o.write('tree:  ' + '  '.join('%s %d' % (c, counts[c]) for c in ['AT', 'MAIN', 'OTHER', 'ELSE', 'NA', 'MISSING', 'LOST']) + '\n')
        o.write('by state (tree): ' + '; '.join('%s %s' % (s, dict(by_state[s])) for s in ['made', 'edit', 'back', 'undo', 'redo', 'reopen']) + '\n')
        o.write('\nLOST (%d):\n' % len(lost))
        for k in lost:
            o.write('  ' + ' '.join(k) + '\n')
        o.write('\nELSE (%d):\n' % len(elsewhere))
        for k in elsewhere:
            o.write('  ' + ' '.join(k) + '\n')
        o.write('\nOTHER (%d):\n' % len(other))
        for k in other:
            tf = t.get(k)
            o.write('  ' + ' '.join(k) + '\t' + (tf[4] + ' ' + (tf[7] if len(tf) > 7 else '') if tf else 'missing') + '\n')
    print(open(prefix + '-counts.txt').read()[:3000])

main()
