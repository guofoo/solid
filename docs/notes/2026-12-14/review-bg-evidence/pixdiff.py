#!/usr/bin/env python3
"""Count differing pixels between pics/<doc>/p/X.png and pics/<doc>/m/X.png (via sips to BMP), and
write a mask PNG-free summary: the bounding boxes of differing regions by window area."""
import struct, subprocess, sys, zlib
from pathlib import Path
S = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewBG')

def bmp(png):
    out = S / 'bmp' / (png.parent.parent.name + '-' + png.parent.name + '-' + png.stem + '.bmp')
    out.parent.mkdir(exist_ok=True)
    subprocess.run(['sips', '-s', 'format', 'bmp', str(png), '--out', str(out)], capture_output=True, check=True)
    b = out.read_bytes()
    off = struct.unpack_from('<I', b, 10)[0]
    w, h = struct.unpack_from('<ii', b, 18)
    bpp = struct.unpack_from('<H', b, 28)[0]
    row = ((w * bpp // 8) + 3) & ~3
    return w, abs(h), bpp // 8, row, off, b, h > 0

def regions(dw, dh):
    pass

def compare(a, b, scale_note=''):
    wa, ha, pa, ra, oa, ba, upa = bmp(a)
    wb, hb, pb, rb, ob, bb, upb = bmp(b)
    if (wa, ha) != (wb, hb):
        return f'size differs {wa}x{ha} vs {wb}x{hb}'
    n = 0; boxes = {}; big = [0, 0]
    cell = 40
    for y in range(ha):
        ya = (ha - 1 - y) if upa else y
        yb = (hb - 1 - y) if upb else y
        la = ba[oa + ya * ra: oa + ya * ra + wa * pa]
        lb = bb[ob + yb * rb: ob + yb * rb + wb * pb]
        if la == lb: continue
        for x in range(wa):
            ca, cb = la[x * pa: x * pa + 3], lb[x * pb: x * pb + 3]
            if ca != cb:
                n += 1
                d = max(abs(i - j) for i, j in zip(ca, cb))
                big[0] = max(big[0], d)
                if d > 48: big[1] += 1
                k = (x // cell, y // cell)
                boxes[k] = boxes.get(k, 0) + 1
    return n, wa, ha, boxes, big

for doc in sys.argv[1:]:
    for a in sorted((S / 'pics' / doc / 'p').glob('*.png')):
        b = S / 'pics' / doc / 'm' / a.name
        if not b.exists(): print(doc, a.name, 'no main picture'); continue
        r = compare(a, b)
        if isinstance(r, str): print(doc, a.name, r); continue
        n, w, h, boxes, big = r
        # merge cells into rough areas: list the cells with most differing pixels
        top = sorted(boxes.items(), key=lambda kv: -kv[1])[:8]
        print(f'{doc} {a.name}: {n} of {w*h} pixels differ (max channel delta {big[0]}, {big[1]} over 48); cells(x,y px):', ' '.join(f'({k[0]*40},{k[1]*40}):{v}' for k, v in top))
