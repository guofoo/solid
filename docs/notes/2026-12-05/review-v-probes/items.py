#!/usr/bin/env python3
"""Item-level moves-only check, independent of the line matcher.

Splits each file into items by brace depth: top-level items, and inside `impl ... {` and
`mod name {` blocks, their members (keyed by the enclosing header). Leading comments, doc
comments and attributes belong to the item that follows. Each item's text is normalised
(whitespace collapsed per line, blank lines dropped, a leading visibility stripped on every
line, `use`/`mod x;` lines dropped). Then the multisets of (container header, item text) are
compared, old vs new, and every difference is printed in full.
"""
import re, sys, collections

ROOT = sys.argv[1]
OLD = [f"{ROOT}/oldtree/crates/viewport/src/view.rs",
       f"{ROOT}/oldtree/crates/viewport/src/view/picking.rs",
       f"{ROOT}/oldtree/crates/viewport/src/view/sketch.rs"]
NEWD = f"{ROOT}/new/crates/viewport/src/view"
NEW = [f"{ROOT}/new/crates/viewport/src/view.rs"] + [
    f"{NEWD}/{n}" for n in ["picking.rs", "sketch.rs", "camera.rs", "drag.rs", "draw.rs", "events.rs",
                            "reference.rs", "scene.rs", "script.rs", "selection.rs", "shaders.rs", "state.rs"]]
VIS = re.compile(r'^pub(\((super|crate|self|in [^)]*)\))?\s+')

def braces(line):
    """Net brace count outside strings, chars and // comments (rough but adequate here)."""
    d, i, n = 0, 0, len(line)
    in_str = False
    while i < n:
        c = line[i]
        if in_str:
            if c == '\\': i += 2; continue
            if c == '"': in_str = False
        else:
            if c == '/' and i + 1 < n and line[i + 1] == '/': break
            if c == '"': in_str = True
            elif c == "'" and i + 2 < n and line[i + 2] == "'": i += 3; continue
            elif c == "'" and i + 3 < n and line[i + 1] == '\\' and line[i + 3] == "'": i += 4; continue
            elif c == '{': d += 1
            elif c == '}': d -= 1
        i += 1
    return d

def norm_line(s):
    s = ' '.join(s.split())
    m = VIS.match(s)
    return s[m.end():] if m else s

def is_use(s):
    t = norm_line(s)
    return (t.startswith('use ') and not t.startswith('use mod.')) or (t.startswith('mod ') and t.endswith(';'))

def items(lines, container, out, fname, base):
    """lines: list of (lineno, text) at one nesting level."""
    pend = []
    i = 0
    while i < len(lines):
        no, raw = lines[i]
        s = ' '.join(raw.split())
        if not s:
            i += 1; continue
        if is_use(raw) and not pend:
            # multi-line use
            while not ' '.join(lines[i][1].split()).endswith(';'):
                i += 1
            i += 1; continue
        if s.startswith('//') or s.startswith('#['):
            pend.append((no, raw)); i += 1; continue
        # start of an item: gather to balance
        start = i
        depth = braces(raw)
        body = [(no, raw)]
        opened = '{' in raw.split('//')[0]
        while not ((depth == 0 and (opened or s.endswith(';') or s.endswith(','))) ) and i + 1 < len(lines):
            i += 1
            body.append(lines[i])
            depth += braces(lines[i][1])
            if '{' in lines[i][1]: opened = True
            s = ' '.join(lines[i][1].split())
        i += 1
        head = norm_line(body[0][1])
        container_like = (re.match(r'^(unsafe )?impl\b', head) or re.match(r'^mod \w+ \{', head)) and len(body) > 1
        if container_like:
            hdr = ' | '.join(norm_line(x[1]) for x in pend) + ' || ' + head
            inner = body[1:-1]
            out.append((container, hdr + ' {HEADER}', fname, body[0][0]))
            items(inner, container + ' >> ' + head, out, fname, base)
        else:
            text = '\n'.join(norm_line(x[1]) for x in pend + body if x[1].strip() and not is_use(x[1]))
            out.append((container, text, fname, (pend + body)[0][0]))
        pend = []
    if pend:
        out.append((container, '\n'.join(norm_line(x[1]) for x in pend), fname, pend[0][0]))

def collect(files):
    out = []
    for f in files:
        ls = list(enumerate(open(f).read().split('\n'), 1))
        items(ls, '', out, f.split('/src/')[1], 0)
    return out

o = collect(OLD); n = collect(NEW)
# compare members by (container type, text) but ignore container for top-level vs impl split:
key = lambda x: (re.sub(r'^ >> ', '', x[0]), x[1])
co = collections.Counter(key(x) for x in o if not x[1].endswith('{HEADER}'))
cn = collections.Counter(key(x) for x in n if not x[1].endswith('{HEADER}'))
print(f"old items {sum(co.values())}, new items {sum(cn.values())}")
oo, nn = co - cn, cn - co
print("\n== items only in OLD ==")
for x in o:
    k = key(x)
    if oo[k] > 0:
        oo[k] -= 1; print(f"--- {x[2]}:{x[3]} in [{k[0]}]\n{k[1]}\n")
print("\n== items only in NEW ==")
for x in n:
    k = key(x)
    if nn[k] > 0:
        nn[k] -= 1; print(f"--- {x[2]}:{x[3]} in [{k[0]}]\n{k[1]}\n")
print("\n== container headers OLD ==")
for x in o:
    if x[1].endswith('{HEADER}'): print(f"  {x[2]}:{x[3]} [{x[0]}] {x[1]}")
print("\n== container headers NEW ==")
for x in n:
    if x[1].endswith('{HEADER}'): print(f"  {x[2]}:{x[3]} [{x[0]}] {x[1]}")
