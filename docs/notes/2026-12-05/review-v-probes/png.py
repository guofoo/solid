#!/usr/bin/env python3
"""Minimal PNG reader (8-bit RGB/RGBA, non-interlaced) and frame tools, no external crates.

png.py diff a.png b.png            -> differing pixel count and bounding box
png.py edge a.png vx vy vw vh      -> a point on a dark outline near the view's middle
png.py face a.png vx vy vw vh      -> a point inside a body's shading near the view's middle
png.py same a.png b.png            -> exit 0 if identical pixels
"""
import sys, zlib, struct

def read(path):
    data = open(path, 'rb').read()
    assert data[:8] == b'\x89PNG\r\n\x1a\n'
    pos, idat = 8, b''
    while pos < len(data):
        ln, typ = struct.unpack('>I4s', data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + ln]
        if typ == b'IHDR':
            w, h, depth, ctype, _, _, inter = struct.unpack('>IIBBBBB', chunk)
            assert depth == 8 and inter == 0 and ctype in (2, 6), (depth, ctype, inter)
        elif typ == b'IDAT':
            idat += chunk
        pos += 12 + ln
    bpp = 4 if ctype == 6 else 3
    raw = zlib.decompress(idat)
    stride = w * bpp
    out = bytearray(h * stride)
    prev = bytearray(stride)
    i = 0
    for y in range(h):
        f = raw[i]; i += 1
        line = bytearray(raw[i:i + stride]); i += stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x] + a) & 255
            elif f == 2: line[x] = (line[x] + b) & 255
            elif f == 3: line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif f == 4:
                p = a + b - c; pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        out[y * stride:(y + 1) * stride] = line
        prev = line
    return w, h, bpp, out

def px(img, x, y):
    w, h, bpp, d = img
    o = (y * w + x) * bpp
    return d[o], d[o + 1], d[o + 2]

def near_middle(img, view, ok):
    w, h, bpp, d = img
    vx, vy, vw, vh = view
    cx, cy = vx + vw // 2, vy + vh // 2
    best = None
    for r in range(0, min(vw, vh) // 2):
        for dy in range(-r, r + 1):
            for dx in (-r, r) if abs(dy) != r else range(-r, r + 1):
                x, y = cx + dx, cy + dy
                if vx + 5 < x < vx + vw - 5 and vy + 5 < y < vy + vh - 5 and ok(img, x, y):
                    return x, y
    return None

def dark(img, x, y):
    r, g, b = px(img, x, y)
    return r < 70 and g < 75 and b < 95

def body(img, x, y):
    c = px(img, x, y)
    if not (200 < sum(c) < 600):
        return False
    for dx in range(-5, 6):
        for dy in range(-5, 6):
            q = px(img, x + dx, y + dy)
            if max(abs(q[i] - c[i]) for i in range(3)) > 12:
                return False
    return True

if __name__ == '__main__':
    cmd = sys.argv[1]
    if cmd in ('diff', 'same'):
        a, b = read(sys.argv[2]), read(sys.argv[3])
        if a[:2] != b[:2]:
            print(f"size differs {a[:2]} {b[:2]}"); sys.exit(1)
        w, h = a[:2]
        if a[3] == b[3]:
            print("0 pixels differ"); sys.exit(0)
        n, box = 0, [w, h, -1, -1]
        for y in range(h):
            for x in range(w):
                if px(a, x, y) != px(b, x, y):
                    n += 1
                    box = [min(box[0], x), min(box[1], y), max(box[2], x), max(box[3], y)]
        if cmd == 'same':
            sys.exit(0 if n == 0 else 1)
        print(f"{n} pixels differ" + (f", box x {box[0]}..{box[2]} y {box[1]}..{box[3]}" if n else ""))
    else:
        img = read(sys.argv[2])
        view = tuple(int(float(v)) for v in sys.argv[3:7])
        p = near_middle(img, view, dark if cmd == 'edge' else body)
        if p is None:
            sys.exit(1)
        print(*p)
