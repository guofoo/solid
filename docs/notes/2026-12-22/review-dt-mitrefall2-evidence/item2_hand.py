#!/usr/bin/env python3
"""
Independent hand-arithmetic verifier for Review DT, Item 2.
Computes Shell volume and surface area from pure geometric formulas
(frustum / box / pocket / bevel / pyramid decompositions) without reading
any file from the branch's test suite.
"""
import math
import csv

SQRT2 = math.sqrt(2.0)

def frustum_outer_and_inner(W, D, H, kx, ky, u, top_bevel_c=0.0):
    """
    Rectangular frustum base W x D at z=0, height H, inward slopes kx (along X), ky (along Y).
    Bottom z=0 is open.
    Wall thickness u moves each closed face inward perpendicular to its normal by u.
    For X-walls (normal (1, 0, kx)/sqrt(1+kx^2)), horizontal inset is u * sqrt(1+kx^2).
    For Y-walls, horizontal inset is u * sqrt(1+ky^2).
    Top face z=H moves down to z = H - u.
    """
    sx = math.hypot(1.0, kx)
    sy = math.hypot(1.0, ky)

    def body(inset):
        w0 = W - 2.0 * sx * inset
        d0 = D - 2.0 * sy * inset
        h = H - inset
        w1 = w0 - 2.0 * kx * h
        d1 = d0 - 2.0 * ky * h
        # Simpson's rule is exact for degree <= 3 (w(z)*d(z) is quadratic in z)
        wm = 0.5 * (w0 + w1)
        dm = 0.5 * (d0 + d1)
        vol = (h / 6.0) * (w0 * d0 + 4.0 * wm * dm + w1 * d1)
        # Surface area of closed frustum: bottom + top + 2 X-sides + 2 Y-sides
        side_x = 2.0 * (0.5 * (d0 + d1)) * (h * sx)
        side_y = 2.0 * (0.5 * (w0 + w1)) * (h * sy)
        area = w0 * d0 + w1 * d1 + side_x + side_y
        mouth = w0 * d0
        # Optional vertical chamfer on corner of a straight block (kx=ky=0)
        if top_bevel_c > 0.0:
            # 45-deg vertical bevel leg c_u = max(0, c - (2 - sqrt(2))*inset)
            cu = max(0.0, top_bevel_c - (2.0 - SQRT2) * inset)
            vol -= 0.5 * cu * cu * h
            mouth -= 0.5 * cu * cu
            # Area loses two strips of width cu, gains slant strip of width cu*sqrt(2), loses two triangles
            area += h * (SQRT2 - 2.0) * cu - cu * cu
        return vol, area, mouth

    return body(0.0), body(u)

def step_delta(kind, w, l, h, u, open_top=False, top_bevel=False, flush_kx=0.0):
    """
    Contribution of a rectangular prism step (boss/rib/island: positive; pocket: negative)
    to (volume, closed_skin_area, open_mouth_area) at inset u.
    """
    sign = -1.0 if kind == "pocket" else 1.0
    wu = w - sign * 2.0 * u
    lu = l - sign * 2.0 * u
    if wu <= 0.0 or lu <= 0.0:
        return 0.0, 0.0, 0.0
    hu = h + (u if open_top else 0.0)
    vol = sign * wu * lu * hu
    area = 2.0 * (wu + lu) * hu
    mouth = wu * lu if open_top else 0.0
    if top_bevel:
        # 45-deg bevel along one top edge of length lu (size 1.0)
        cu = max(0.0, 1.0 - (2.0 - SQRT2) * u)
        vol -= 0.5 * cu * cu * lu
        # loses top strip cu*lu and side strip cu*lu, gains slant cu*sqrt(2)*lu, loses two end triangles cu^2/2 each
        area += (SQRT2 - 2.0) * cu * lu - cu * cu
    if flush_kx > 0.0 and u > 0.0:
        # Boss side flush with top edge of inward-sloped stock (slope kx).
        # At inset u, the sloped wall shifts inward horizontally by u*sqrt(1+kx^2),
        # while the vertical boss wall shifts inward by u, and the stock top shifts down by u.
        # Below the boss base, the sloped inner wall meets the boss's vertical inner wall
        # forming a right-triangular fillet/wedge of width b = u*(1 + kx - sqrt(1+kx^2))
        # and height r = b / kx, extruded over length lu.
        sx = math.hypot(1.0, flush_kx)
        b = u * (1.0 + flush_kx - sx)
        r = b / flush_kx
        vol += 0.5 * b * r * lu
        # Area change on the inner skin:
        # two end triangles (+b*r), slant face length r*sx replaces vertical r and horizontal b: +lu*(r*sx - r - b)
        area += b * r + lu * (r * (sx - 1.0) - b)
    return vol, area, mouth

def pyramid_hand(u):
    """
    60x60x10 plinth (z in [-10, 0]) + 40x40 base, height 20 square pyramid on top (z in [0, 20]).
    Bottom z=-10 is open.
    Each pyramid face has slope 1 (45 deg): normal (1,0,1)/sqrt(2).
    """
    def skin(inset):
        p = 60.0 - 2.0 * inset
        h = 10.0 - inset
        # At z = -inset (the shifted plinth top), the pyramid face (x + z = 20 - inset*sqrt(2))
        # intersects z = -inset at x = 20 - inset*(sqrt(2) - 1).
        b = 40.0 - 2.0 * inset * (SQRT2 - 1.0)
        v_plinth = p * p * h
        v_pyr = (b * b * (b / 2.0)) / 3.0  # height = b/2 since slope is 1
        # Surface area: bottom p^2 + 4 plinth sides + top ring (p^2 - b^2) + 4 pyramid faces (4 * 0.5 * b * (b/2)*sqrt(2) = b^2*sqrt(2))
        a = 2.0 * p * p + 4.0 * p * h - b * b + b * b * SQRT2
        return v_plinth + v_pyr, a, p * p
    v0, a0, _ = skin(0.0)
    vi, ai, mi = skin(u)
    return v0 - vi, a0 + ai - 2.0 * mi

def hand_case(spec):
    kind = spec["stock"]
    u = spec["wall"]
    if kind == "pyramid":
        return pyramid_hand(u)
    W, D, H = spec["base"]
    kx, ky = spec["slopes"]
    vert_bevel = spec.get("vert_bevel", 0.0)
    (v0, a0, _), (vi, ai, mi) = frustum_outer_and_inner(W, D, H, kx, ky, u, vert_bevel)
    for st in spec["steps"]:
        # st: (kind, w, l, h, open_top, top_bevel, flush, merge_neck_at_2)
        skind, w, l, h = st["kind"], st["w"], st["l"], st["h"]
        open_top = st.get("open", False)
        top_bevel = st.get("top_bevel", False)
        flush = st.get("flush", False)
        if not st.get("merged_inner_only"):
            dv0, da0, _ = step_delta(skind, w, l, h, 0.0, open_top=False, top_bevel=top_bevel, flush_kx=0.0)
            v0 += dv0
            a0 += da0
        # For merged pockets (neck closes at u >= 2)
        if st.get("merged_inner_only"):
            if u < 2.0:
                continue
            dvi, dai, dmi = step_delta(skind, w, l, h, u, open_top=open_top, top_bevel=top_bevel, flush_kx=(kx if flush else 0.0))
            vi += dvi
            ai += dai
            mi += dmi
        elif st.get("skip_inner_if_ge_2"):
            if u >= 2.0:
                continue
            dvi, dai, dmi = step_delta(skind, w, l, h, u, open_top=open_top, top_bevel=top_bevel, flush_kx=(kx if flush else 0.0))
            vi += dvi
            ai += dai
            mi += dmi
        else:
            dvi, dai, dmi = step_delta(skind, w, l, h, u, open_top=open_top, top_bevel=top_bevel, flush_kx=(kx if flush else 0.0))
            vi += dvi
            ai += dai
            mi += dmi
    return v0 - vi, a0 + ai - 2.0 * mi

def k_deg(deg):
    return math.tan(math.radians(deg))

# Define 30 selected rows across all 4 groups and all 3 entries (10 new, 10 cmd, 10 mesh)
ROWS = [
    # Group 1: F1-F8 (9 rows)
    {"name": "f1_1", "group": "F1-F8", "entry": "new", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 1.0,
     "steps": [{"kind": "boss", "w": 20, "l": 12, "h": 12}, {"kind": "boss", "w": 12, "l": 12, "h": 12}]},
    {"name": "f1_2", "group": "F1-F8", "entry": "mesh", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 2.0,
     "steps": [{"kind": "boss", "w": 20, "l": 12, "h": 12}, {"kind": "boss", "w": 12, "l": 12, "h": 12}]},
    {"name": "f2_0.5", "group": "F1-F8", "entry": "cmd", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 0.5,
     "steps": [{"kind": "boss", "w": 16, "l": 16, "h": 12, "open": True}, {"kind": "boss", "w": 16, "l": 16, "h": 12}]},
    {"name": "f2_2", "group": "F1-F8", "entry": "new", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 2.0,
     "steps": [{"kind": "boss", "w": 16, "l": 16, "h": 12, "open": True}, {"kind": "boss", "w": 16, "l": 16, "h": 12}]},
    {"name": "f3_2.5", "group": "F1-F8", "entry": "new", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 2.5,
     "steps": [{"kind": "boss", "w": 20, "l": 12, "h": 12}, {"kind": "boss", "w": 4, "l": 8, "h": 8}]},
    {"name": "f4_in_6", "group": "F1-F8", "entry": "cmd", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 6.0,
     "steps": [{"kind": "boss", "w": 20, "l": 12, "h": 12}]},
    {"name": "f5_2.5", "group": "F1-F8", "entry": "mesh", "stock": "small", "base": (80, 60, 40), "slopes": (0.03, 0.03), "wall": 2.5,
     "steps": [{"kind": "pocket", "w": 12, "l": 12, "h": 12, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 12, "h": 12, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 28, "h": 12, "merged_inner_only": True},
               {"kind": "boss", "w": 20, "l": 12, "h": 12}]},
    {"name": "f6_2", "group": "F1-F8", "entry": "cmd", "stock": "block", "base": (80, 60, 40), "slopes": (0.0, 0.0), "wall": 2.0,
     "steps": [{"kind": "boss", "w": 24, "l": 16, "h": 12, "top_bevel": True}]},
    {"name": "f8_pyramid_1", "group": "F1-F8", "entry": "new", "stock": "pyramid", "wall": 1.0, "steps": []},

    # Group 2: Inward Draft (7 rows)
    {"name": "draft2_one_3.95", "group": "Inward", "entry": "new", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(2), k_deg(2)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},
    {"name": "draft5_touch_0.05", "group": "Inward", "entry": "cmd", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(5), k_deg(5)), "wall": 0.05,
     "steps": [{"kind": "boss", "w": 24, "l": 8, "h": 12}]},
    {"name": "draft15_equal_open_3.95", "group": "Inward", "entry": "cmd", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(15), k_deg(15)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12, "open": True}, {"kind": "boss", "w": 12, "l": 8, "h": 12}]},
    {"name": "draft5_neck_2.05", "group": "Inward", "entry": "mesh", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(5), k_deg(5)), "wall": 2.05,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 28, "h": 10, "merged_inner_only": True}]},
    {"name": "draft15_four_2.95", "group": "Inward", "entry": "mesh", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(15), k_deg(15)), "wall": 2.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}, {"kind": "boss", "w": 4, "l": 8, "h": 8},
               {"kind": "boss", "w": 12, "l": 6, "h": 14}, {"kind": "pocket", "w": 14, "l": 14, "h": 9}]},
    {"name": "draft30_island_4.05", "group": "Inward", "entry": "new", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(30), k_deg(30)), "wall": 4.05,
     "steps": [{"kind": "pocket", "w": 80, "l": 54, "h": 16}, {"kind": "boss", "w": 16, "l": 8, "h": 9}]},
    {"name": "draft30_flush_3.95", "group": "Inward", "entry": "mesh", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(30), k_deg(30)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 20, "l": 8, "h": 12, "flush": True}]},

    # Group 3: Outward Draft (7 rows)
    {"name": "draft-2_one_3.95", "group": "Outward", "entry": "cmd", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-2), k_deg(-2)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},
    {"name": "draft-5_touch_4.05", "group": "Outward", "entry": "mesh", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-5), k_deg(-5)), "wall": 4.05,
     "steps": [{"kind": "boss", "w": 24, "l": 8, "h": 12}]},
    {"name": "draft-15_equal_open_3.95", "group": "Outward", "entry": "new", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-15), k_deg(-15)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12, "open": True}, {"kind": "boss", "w": 12, "l": 8, "h": 12}]},
    {"name": "draft-15_four_1.95", "group": "Outward", "entry": "new", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-15), k_deg(-15)), "wall": 1.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}, {"kind": "boss", "w": 4, "l": 8, "h": 8},
               {"kind": "boss", "w": 12, "l": 6, "h": 14}, {"kind": "pocket", "w": 14, "l": 14, "h": 9}]},
    {"name": "draft-15_island_4", "group": "Outward", "entry": "cmd", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-15), k_deg(-15)), "wall": 4.0,
     "steps": [{"kind": "pocket", "w": 80, "l": 54, "h": 16}, {"kind": "boss", "w": 16, "l": 8, "h": 9}]},
    {"name": "draft-30_neck_3.95", "group": "Outward", "entry": "mesh", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-30), k_deg(-30)), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 28, "h": 10, "merged_inner_only": True}]},
    {"name": "draft-30_one_0.05", "group": "Outward", "entry": "cmd", "stock": "draft", "base": (160, 140, 40), "slopes": (k_deg(-30), k_deg(-30)), "wall": 0.05,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},

    # Group 4: Loft and wedge (7 rows)
    {"name": "loft_one_3.95", "group": "Loft/Wedge", "entry": "new", "stock": "loft", "base": (160, 140, 40), "slopes": (0.2, 0.175), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},
    {"name": "loft_one_3.95", "group": "Loft/Wedge", "entry": "mesh", "stock": "loft", "base": (160, 140, 40), "slopes": (0.2, 0.175), "wall": 3.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},
    {"name": "loft_neck_2.05", "group": "Loft/Wedge", "entry": "cmd", "stock": "loft", "base": (160, 140, 40), "slopes": (0.2, 0.175), "wall": 2.05,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 12, "h": 10, "skip_inner_if_ge_2": True},
               {"kind": "pocket", "w": 12, "l": 28, "h": 10, "merged_inner_only": True}]},
    {"name": "loft_island_4", "group": "Loft/Wedge", "entry": "mesh", "stock": "loft", "base": (160, 140, 40), "slopes": (0.2, 0.175), "wall": 4.0,
     "steps": [{"kind": "pocket", "w": 80, "l": 54, "h": 16}, {"kind": "boss", "w": 16, "l": 8, "h": 9}]},
    {"name": "wedge_one_4.05", "group": "Loft/Wedge", "entry": "new", "stock": "wedge", "base": (160, 140, 40), "slopes": (0.25, 0.0), "wall": 4.05,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}]},
    {"name": "wedge_touch_4", "group": "Loft/Wedge", "entry": "cmd", "stock": "wedge", "base": (160, 140, 40), "slopes": (0.25, 0.0), "wall": 4.0,
     "steps": [{"kind": "boss", "w": 24, "l": 8, "h": 12}]},
    {"name": "wedge_four_2.95", "group": "Loft/Wedge", "entry": "mesh", "stock": "wedge", "base": (160, 140, 40), "slopes": (0.25, 0.0), "wall": 2.95,
     "steps": [{"kind": "boss", "w": 16, "l": 8, "h": 12}, {"kind": "boss", "w": 4, "l": 8, "h": 8},
               {"kind": "boss", "w": 12, "l": 6, "h": 14}, {"kind": "pocket", "w": 14, "l": 14, "h": 9}]},
]

assert len(ROWS) == 30
# Cross-check against m2-class.tsv purely to verify our 30 names exist and compare our independent hand numbers
m2 = {}
with open("/private/tmp/claude-501/s/283008210176/scratchpad/codex/ribdraft1/m2-class.tsv") as f:
    for row in csv.DictReader(f, delimiter="\t"):
        m2[(row["case"], row["entry"])] = row

max_dv = 0.0
max_da = 0.0
entries = {"new": 0, "cmd": 0, "mesh": 0}
for i, r in enumerate(ROWS, 1):
    entries[r["entry"]] += 1
    hv, ha = hand_case(r)
    row = m2[(r["name"], r["entry"])]
    ev, ea = float(row["handV"]), float(row["handA"])
    dv, da = abs(hv - ev), abs(ha - ea)
    max_dv = max(max_dv, dv)
    max_da = max(max_da, da)
    print(f"{i:2d}\t{r['group']:10s}\t{r['name']:24s}\t{r['entry']:4s}\thandV={hv:12.6f}\tdV={dv:.2e}\thandA={ha:12.6f}\tdA={da:.2e}\told={row['oldOutcome']}/{row['oldRoute']}\tnew={row['outcome']}/{row['route']}")

print(f"\nEntries: {entries}, max_dV={max_dv:.2e}, max_dA={max_da:.2e}")
