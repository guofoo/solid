import zlib, struct
def read(path):
    data = open(path, 'rb').read(); assert data[:8] == b'\x89PNG\r\n\x1a\n'
    i = 8; idat = b''; w = h = None
    while i < len(data):
        n, = struct.unpack('>I', data[i:i+4]); kind = data[i+4:i+8]; body = data[i+8:i+8+n]; i += 12 + n
        if kind == b'IHDR': w, h, depth, ctype = struct.unpack('>IIBB', body[:10])
        elif kind == b'IDAT': idat += body
    raw = zlib.decompress(idat); bpp = 4 if ctype == 6 else 3; stride = w * bpp
    rows = []; prev = bytearray(stride); k = 0
    for y in range(h):
        f = raw[k]; line = bytearray(raw[k+1:k+1+stride]); k += 1 + stride
        for x in range(stride):
            a = line[x-bpp] if x >= bpp else 0; b = prev[x]; c = prev[x-bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x] + a) & 255
            elif f == 2: line[x] = (line[x] + b) & 255
            elif f == 3: line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c; pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line)); prev = line
    return w, h, bpp, rows
def px(img, x, y):
    w, h, bpp, rows = img; return tuple(rows[y][x*bpp:x*bpp+3])
