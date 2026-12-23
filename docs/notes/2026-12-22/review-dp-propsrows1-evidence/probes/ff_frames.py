"""Read a rec folder: the panel region's distinct states, the first frame with the Rebuild
button as in the last frame, and whether that frame's panel is the last frame's.
Usage: ff_frames.py RECDIR panel_x0 rb_x rb_y rb_w rb_h  (window layout points)"""
import os, sys, glob, json
sys.path.insert(0, os.path.dirname(__file__))
from wl import decode_png

d = sys.argv[1]
px0, rbx, rby, rbw, rbh = map(float, sys.argv[2:7])
frames = sorted(glob.glob(os.path.join(d, "frame_*.png")))
if len(frames) > 600:
    raise SystemExit("too many frames")
W = H = None


def region(img, x0, y0, x1, y1):
    w, h, b, data = img
    st = w * b
    out = []
    for y in range(max(0, y0), min(h, y1)):
        out.append(data[y * st + max(0, x0) * b: y * st + min(w, x1) * b])
    return b"".join(out)


imgs = []
for f in frames:
    imgs.append((os.path.basename(f), decode_png(f)))
w0 = imgs[-1][1][0]
# scale: frames may be smaller than the window
import re
scale = w0 / float(sys.argv[7]) if len(sys.argv) > 7 else 1.0
def S(v):
    return int(round(v * scale))
last = imgs[-1][1]
panel = lambda im: region(im, S(px0), 0, im[0], im[1])
rb = lambda im: region(im, S(rbx) + 1, S(rby) + 1, S(rbx + rbw) - 1, S(rby + rbh) - 1)
states, prev = [], None
first_rb = None
for name, im in imgs:
    p = panel(im)
    if p != prev:
        states.append(name)
        prev = p
    if first_rb is None and rb(im) == rb(last):
        first_rb = name
print("frames", len(imgs), "scale", scale)
print("panel states (frame where each begins):", states)
print("first frame with Rebuild as at the end:", first_rb)
if first_rb:
    i = [n for n, _ in imgs].index(first_rb)
    same = [panel(imgs[j][1]) == panel(last) for j in range(i, len(imgs))]
    print("panel equals the last frame's from that frame on:", all(same), "first frame equal:", same[0],
          "frames after it that differ:", same.count(False))
