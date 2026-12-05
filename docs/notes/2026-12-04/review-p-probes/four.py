# Review M (visit5): the four that must agree. Status, the tree's lit rows (read from a frame's pixels),
# Properties' name field, and then what Delete removes.
import zlib, struct, re, json
from mw import *
def png_pixels(path):
    data = open(path, 'rb').read(); assert data[:8] == b'\x89PNG\r\n\x1a\n'
    pos, idat, w = 8, b'', None
    while pos < len(data):
        n, = struct.unpack('>I', data[pos:pos+4]); kind = data[pos+4:pos+8]; body = data[pos+8:pos+8+n]; pos += 12+n
        if kind == b'IHDR': w, h, depth, ctype = struct.unpack('>IIBB', body[:10])
        elif kind == b'IDAT': idat += body
    bpp = {6: 4, 2: 3}[ctype]; raw = zlib.decompress(idat); stride = w*bpp; rows = []; prev = bytearray(stride); i = 0
    for _ in range(h):
        f = raw[i]; line = bytearray(raw[i+1:i+1+stride]); i += 1+stride
        for x in range(stride):
            a = line[x-bpp] if x >= bpp else 0; b = prev[x]; c = prev[x-bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x]+a) & 255
            elif f == 2: line[x] = (line[x]+b) & 255
            elif f == 3: line[x] = (line[x]+(a+b)//2) & 255
            elif f == 4:
                p = a+b-c; pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
                line[x] = (line[x]+(a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line); prev = line
    return w, h, bpp, rows
def lit_rows(w, tag):
    path = WORK/(tag+'.png'); w.rc('grab', f'out={path}')
    W, H, bpp, rows = png_pixels(path)
    sx = W/1320
    lit = []
    for m in re.finditer(r'button "([^"]*)" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui()):
        name, x, y, ww, hh = m[1], *map(int, m.groups()[1:])
        if x < 40 or x > 230 or y < 130: continue
        px, py = int((x+ww-6)*sx), int((y+hh//2)*sx)
        r, g, b = rows[py][px*bpp:px*bpp+3]
        if b > r+12: lit.append(name)
    return lit
def four(w, tag):
    st = w.status(); props = re.findall(r'text_field ="([^"]*)" focusable,editable 1154,1[0-9]{2} ', w.ui())[:1]
    return dict(status=st, lit=lit_rows(w, tag), properties=props)
