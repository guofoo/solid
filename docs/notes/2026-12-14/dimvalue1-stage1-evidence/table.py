"""The table: each kind by each route by each state, a fresh placement for each key.

python3 -I table.py [filter]   -> appends to results.jsonl
"""
import sys, json, time, shutil
sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1")
from dv import *
import pngread

OUT = f"{D}/results.jsonl"
CELLS = f"{D}/parts/cells"
os.makedirs(CELLS, exist_ok=True)

# --- geometry (mm on Top, new document; nothing on an axis) ----------------------------------
L1 = ((20, 20), (30, 20)); L2 = ((20, 40), (40, 40)); L3 = ((-40, 20), (-20, 35)); L4 = ((-40, 50), (-20, 50))
CIRCLE = ((-30, -30), (-20, -30)); ARC = ((20, -40), (40, -40), (30, -30)); PT = (50, 20)
CL = ((70, -50), (70, 50))
EMPTY = (-70, -60)          # a click on empty canvas
NEXT_LINE = (-30, 50)       # a click on the next line (L4)


def draw_lines(app, lines):
    app.press("Line")
    for a, b in lines:
        app.at(*a); app.at(*b); app.key("Escape")


def draw_free(app, kind):
    app.press("Sketch Top")
    draw_lines(app, [L1, L2, L3, L4])
    app.press("Circle"); app.at(*CIRCLE[0]); app.at(*CIRCLE[1])
    app.press("Arc"); [app.at(*p) for p in ARC]; app.key("Escape")
    app.press("Point"); app.at(*PT)
    app.press("Centreline"); app.at(*CL[0]); app.at(*CL[1]); app.key("Escape")
    app.press("Pick")


def picks_then(app, points, button):
    app.press("Pick")
    app.key("Escape")
    for i, p in enumerate(points):
        app.at(*p, shift=(i > 0))
    app.press(button)


def fix(app, points):
    picks_then(app, points, "Fix")


# The last freedom: per kind, a sketch whose one freedom the dimension takes (L4 drawn and fixed
# as the next line to click).
def draw_last(app, kind):
    app.press("Sketch Top")
    draw_lines(app, [L4])
    fix(app, list(L4))
    if kind in ("length", "two_points"):
        draw_lines(app, [L1]); fix(app, [L1[0]])
    elif kind == "point_line":
        draw_lines(app, [L2]); app.press("Point"); app.at(20, 20)
        fix(app, list(L2)); picks_then(app, [(20, 20), L2[0]], "Vertical")
    elif kind == "parallel":
        draw_lines(app, [L1, L2]); fix(app, list(L1))
        picks_then(app, [L2[0], L1[0]], "Vertical"); picks_then(app, [(25, 20), (30, 40)], "Equal")
    elif kind == "angle":
        draw_lines(app, [L1, L3]); fix(app, list(L1)); fix(app, [L3[0]])
        picks_then(app, [(25, 20), (-30, 27.5)], "Equal")
    elif kind == "circle":
        app.press("Circle"); app.at(*CIRCLE[0]); app.at(*CIRCLE[1]); fix(app, [CIRCLE[0]])
    elif kind == "arc":
        app.press("Arc"); [app.at(*p) for p in (ARC[0], ARC[1], (30, -35))]; app.key("Escape"); fix(app, [ARC[0], ARC[1]])
    elif kind == "point_origin":
        app.press("Point"); app.at(*PT); picks_then(app, [PT, L4[0]], "Vertical")
    elif kind == "line_circle":
        draw_lines(app, [L3]); fix(app, list(L3))
        app.press("Circle"); app.at(-40, -30); app.at(-30, -30)
        app.press("Dimension"); app.at(-40, -20); app.key("Escape"); app.press("Pick"); app.key("Escape")
        picks_then(app, [(-40, -30), L3[0]], "Vertical")
    elif kind == "point_centreline":
        app.press("Centreline"); app.at(70, 20); app.at(70, 60); app.key("Escape")
        fix(app, [(70, 20), (70, 60)])
        app.press("Point"); app.at(*PT); picks_then(app, [PT, (70, 20)], "Horizontal")
    elif kind == "point_axis":
        app.press("Point"); app.at(*PT)
        picks_then(app, [PT, L4[0]], "Vertical")
    app.press("Pick"); app.key("Escape")


# --- kinds: the clicks of the tool route, the picks of the picks-first route -------------------
KINDS = {
    "length": dict(tool=[(25, 20), (25, 12)], picks=[(25, 20)]),
    "two_points": dict(tool=[L1[0], L2[0]], picks=[L1[0], L2[0]]),
    "point_line": dict(tool=[PT, (30, 40)], picks=[PT, (30, 40)]),
    "parallel": dict(tool=[(25, 20), (30, 40)], picks=[(25, 20), (30, 40)]),
    "angle": dict(tool=[(27, 20), (-30, 27.5)], picks=[(27, 20), (-30, 27.5)]),
    "circle": dict(tool=[(-30, -20)], picks=[(-30, -20)]),
    "arc": dict(tool=[(30, -30)], picks=[(30, -30)]),
    "point_origin": dict(tool=[PT, (0, 0)], picks=[PT, (0, 0)]),
    "line_circle": dict(tool=[(-30, 27.5), (-40, -30)], picks=[(-30, 27.5), (-40, -30)]),
    "point_centreline": dict(tool=[PT, (70, 10)], picks=[PT, (70, 10)], place=(60, 30)),
    "point_axis": dict(tool=[PT, (45, 0)], picks=[PT, (45, 0)], place=(45, 8)),
}
# In the last-freedom sketches some operands sit elsewhere.
LAST_OVERRIDE = {
    "point_line": dict(tool=[(20, 20), (30, 40)], picks=[(20, 20), (30, 40)]),
    "line_circle": dict(tool=[(-30, 27.5), (-50, -30)], picks=[(-30, 27.5), (-50, -30)]),
    "point_centreline": dict(tool=[PT, (70, 40)], picks=[PT, (70, 40)], place=(60, 30)),
    "two_points": dict(tool=[L1[0], L1[1]], picks=[L1[0], L1[1]]),
    "point_axis": dict(tool=[(-40, 20), (45, 0)], picks=[(-40, 20), (45, 0)], place=(45, 8)),
    "point_origin": dict(tool=[(-40, 20), (0, 0)], picks=[(-40, 20), (0, 0)]),
    "parallel": dict(tool=[(25, 20), (25, 40)], picks=[(25, 20), (25, 40)]),
    "angle": dict(tool=[(27, 20), (-36, 23)], picks=[(27, 20), (-36, 23)]),
    "arc": dict(tool=[(30, -35)], picks=[(30, -35)]),
}

KEYS = ["none", "digits", "digits_return", "return", "tab", "escape", "click_empty", "click_next_line",
        "size_field_12_return"]


def place(app, kind, route, spec):
    if route == "tool":
        app.press("Dimension")
        for p in spec["tool"]:
            app.at(*p)
        if app.look()["bar"].startswith("Click to place the label") and "place" in spec:
            app.at(*spec["place"])
    elif route == "picks":
        picks_then(app, spec["picks"], "Dimension")
        if app.look()["bar"].startswith("Click to place the label") and "place" in spec:
            app.at(*spec["place"])


def label_pixel(app, tag):
    path = f"{D}/frames/{tag}.png"
    os.makedirs(f"{D}/frames", exist_ok=True)
    app.rc("grab", f"out={path}")
    img = pngread.read(path)
    xs, ys = [], []
    for y in range(125, 775):
        for x in range(235, 1065):
            r, g, b = pngread.pixel(img, x, y)
            if r >= 245 and 65 <= g <= 88 and b <= 15:
                xs.append(x); ys.append(y)
    if not xs:
        return None
    return (sum(xs) / len(xs), sum(ys) / len(ys))


def dims(path, sketch="Sketch 1"):
    cs = sketch_constraints(path, sketch) or []
    return [c for c in cs if "value" in c]


def apply_key(app, key):
    if key == "none":
        return
    if key == "digits":
        app.text("12")
    elif key == "digits_return":
        app.text("12"); app.key("ReturnKey")
    elif key == "return":
        app.key("ReturnKey")
    elif key == "tab":
        app.key("Tab")
    elif key == "escape":
        app.key("Escape")
    elif key == "click_empty":
        app.at(*EMPTY)
    elif key == "click_next_line":
        app.at(*NEXT_LINE)
    elif key == "size_field_12_return":
        app.click(432, 60); app.text("12"); app.key("ReturnKey")


def picked_text(look):
    rows = [r for r in look["panel"] if r.startswith("static_text")]
    # rows[0] is the state line; the picked line, when any, follows it, before the plane's name.
    out = []
    for r in rows[1:]:
        if '"Top (XZ)"' in r or '"Value"' in r:
            break
        out.append(re.sub(r'^static_text "(.*)" \d+,\d+ \d+x\d+.*$', r"\1", r))
    return " | ".join(out)


def run_cell(kind, route, state, key):
    tag = f"{kind}-{route}-{state}-{key}"
    path = f"{CELLS}/{tag}.solid"
    for p in (path,):
        if os.path.exists(p): os.remove(p)
    app = App(path, tag)
    rec = dict(kind=kind, route=route, state=state, key=key)
    try:
        spec = dict(KINDS[kind])
        if state == "last":
            spec.update(LAST_OVERRIDE.get(kind, {}))
            draw_last(app, kind)
        else:
            draw_free(app, kind)
        if state == "over":
            # The same dimension placed first (by the tool), then the route again.
            place(app, kind, "tool", spec)
            app.press("Pick"); app.key("Escape")
        rec["before_save"] = app.save()
        before = dims(path)
        rec["state_line"] = [r for r in app.look()["panel"] if r.startswith("static_text") and '"Name"' not in r][:1]
        place(app, kind, route, spec)
        l = app.look()
        rec["placed"] = dict(bar=l["bar"], focus=l["focus"], value=l["value"], picked=picked_text(l))
        apply_key(app, key)
        l = app.look()
        rec["after"] = dict(bar=l["bar"], focus=l["focus"], value=l["value"], picked=picked_text(l), size=l["size"])
        rec["save_bar"] = app.save()
        after = dims(path)
        rec["new_dims"] = [c for c in after if c["id"] not in {b["id"] for b in before}]
        rec["changed_dims"] = [c for c in after if any(b["id"] == c["id"] and b["value"] != c["value"] for b in before)]
        rec["file_dims"] = len(after)
    except Exception as e:
        rec["error"] = repr(e)
    finally:
        rec["quit"] = app.quit()
    return rec


def main():
    flt = sys.argv[1] if len(sys.argv) > 1 else ""
    states = ["free", "last", "over"]
    with open(OUT, "a") as out:
        for kind in KINDS:
            for route in ["tool", "picks"]:
                for state in states:
                    for key in KEYS:
                        tag = f"{kind}-{route}-{state}-{key}"
                        if flt and not re.search(flt, tag):
                            continue
                        rec = run_cell(kind, route, state, key)
                        out.write(json.dumps(rec) + "\n"); out.flush()
                        print(tag, "|", rec.get("placed", {}).get("bar", rec.get("error")), "||", rec.get("after", {}).get("bar"))


if __name__ == "__main__":
    main()
