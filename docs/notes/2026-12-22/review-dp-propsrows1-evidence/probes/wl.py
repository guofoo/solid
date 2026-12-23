"""Window helpers for review DP. Every loop has a bound on its turns."""
import json, os, re, shutil, struct, subprocess, time, zlib

R = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dp"
BIN = {"trial": R + "/bin/trial", "main": R + "/bin/main"}
LOGF = R + "/logs/windows.log"


def note(line):
    with open(LOGF, "a") as f:
        f.write(time.strftime("%H:%M:%S ") + line + "\n")
    print(line, flush=True)


class Win:
    def __init__(self, tree, tag, part_src, extra_env=None, name=None):
        self.tree, self.tag = tree, tag
        self.dir = os.path.join(R, "win", tree, tag)
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir + "/data")
        os.makedirs(self.dir + "/locks")
        base = name or os.path.basename(part_src).replace(".solid", "")
        # Same path tail on both trees so the title and status line are the same.
        self.part = os.path.join(self.dir, base + ".solid.unchecked")
        if os.path.exists(part_src):
            shutil.copy2(part_src, self.part)
        env = dict(os.environ)
        env.update(MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=self.dir + "/data",
                   SOLID_LOCK_DIR=self.dir + "/locks")
        if extra_env:
            env.update(extra_env)
        self.log = open(self.dir + "/app.log", "wb")
        self.proc = subprocess.Popen([BIN[tree] + "/solid", "--remote", self.part],
                                     stdout=self.log, stderr=subprocess.STDOUT, env=env)
        self.opened = time.strftime("%H:%M:%S")
        self.pid = None
        for _ in range(300):
            if self.proc.poll() is not None:
                break
            m = re.search(rb"\[makepad-remote\]\s+pid=(\d+)", open(self.dir + "/app.log", "rb").read())
            if m:
                self.pid = int(m.group(1))
                break
            time.sleep(0.1)
        if self.pid is None:
            raise RuntimeError(f"{tree}/{tag}: no pid")
        for _ in range(300):
            rc, out = self.rc("ui")
            if rc == 0 and "3D view" in out:
                break
            time.sleep(0.1)
        else:
            raise RuntimeError(f"{tree}/{tag}: no 3D view")

    def rc(self, *args, timeout=60):
        r = subprocess.run([BIN[self.tree] + "/solid-remote", str(self.pid), *args],
                           capture_output=True, text=True, timeout=timeout)
        return r.returncode, r.stdout

    def ui(self):
        return self.rc("ui")[1]

    def props(self):
        out = self.ui()
        i = out.find('static_text "Properties"')
        return out[i:] if i >= 0 else out

    def settle(self, turns=1200):
        """Settled when the app says so, no 'checking' text, and the panel tree reads the
        same twice running. Returns the number of turns used, or raises."""
        last = None
        for t in range(turns):
            rc, s = self.rc("settled")
            p = self.props()
            busy = ("checking exact" in p) or ("building" in p.lower() and "Rebuild" not in p)
            if '"settled":true' in s and not busy and p == last:
                return t
            last = p
            time.sleep(0.25)
        raise RuntimeError(f"{self.tree}/{self.tag}: did not settle in {turns} turns")

    def press(self, name, nth=0):
        rc, out = self.rc("ui", "act", f'q=role=button name="{name}"', f"nth={nth}", "press", "wait=1")
        if "handled" not in out:
            raise RuntimeError(f"press {name!r}: {rc} {out!r}")

    def resize(self, w, h):
        return self.rc("resize", f"w={w}", f"h={h}")

    def grab(self, path):
        rc, out = self.rc("grab", f"out={path}")
        if rc != 0:
            raise RuntimeError(f"grab {path}: {out}")

    def rows(self):
        """Names of the buttons in the Objects list, in order."""
        out = self.ui().splitlines()
        names, inside, ind = [], False, None
        for ln in out:
            if re.match(r"\s*#\w+ list ", ln):
                inside, ind = True, len(ln) - len(ln.lstrip())
                continue
            if inside:
                cur = len(ln) - len(ln.lstrip())
                if cur <= ind:
                    break
                m = re.match(r'\s*#\w+ button "([^"]+)"', ln)
                if m:
                    names.append(m.group(1))
        return names

    def node_json(self, path):
        rc, out = self.rc("ui", "find", f"path={path}", "json=1")
        try:
            return json.loads(out)
        except Exception:
            return out

    def quit(self):
        rc, out = self.rc("quit")
        code = None
        try:
            code = self.proc.wait(timeout=60)
        finally:
            self.log.close()
        note(f"[WINDOW] tree={self.tree} tag={self.tag} pid={self.pid} opened={self.opened} "
             f"ended={time.strftime('%H:%M:%S')} quit_rc={rc} out={out.strip()} proc_exit={code}")
        return rc, code


def decode_png(path):
    data = open(path, "rb").read()
    pos, idat = 8, bytearray()
    while pos < len(data):
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            w, h, bd, ct = struct.unpack(">IIBB", chunk[:10])
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    bpp = 4 if ct == 6 else 3
    raw = zlib.decompress(bytes(idat))
    stride = w * bpp
    out = bytearray(h * stride)
    prev = bytes(stride)
    for row in range(h):
        f = raw[row * (stride + 1)]
        line = bytearray(raw[row * (stride + 1) + 1:(row + 1) * (stride + 1)])
        if f == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 255
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 255
        elif f == 3:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 255
        elif f == 4:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else (b if pb <= pc else c))) & 255
        out[row * stride:(row + 1) * stride] = line
        prev = bytes(line)
    return w, h, bpp, bytes(out)


def png_diff(p1, p2):
    """(count of differing pixels, bounding box) over the whole frame; -1 on a size mismatch."""
    if open(p1, "rb").read() == open(p2, "rb").read():
        return 0, None
    w1, h1, b1, d1 = decode_png(p1)
    w2, h2, b2, d2 = decode_png(p2)
    if (w1, h1, b1) != (w2, h2, b2):
        return -1, ((w1, h1), (w2, h2))
    n, box = 0, [10**9, 10**9, -1, -1]
    st = w1 * b1
    for y in range(h1):
        s1, s2 = d1[y * st:(y + 1) * st], d2[y * st:(y + 1) * st]
        if s1 == s2:
            continue
        for x in range(w1):
            if s1[x * b1:(x + 1) * b1] != s2[x * b1:(x + 1) * b1]:
                n += 1
                box = [min(box[0], x), min(box[1], y), max(box[2], x), max(box[3], y)]
    return n, box
