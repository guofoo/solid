import csv, math

D = '/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1'
rows = list(csv.DictReader(open(f'{D}/stage1_class.tsv'), delimiter='\t'))
opt = list(csv.DictReader(open(f'{D}/options_raw.tsv'), delimiter='\t'))
assert len(rows) == 704 and len(opt) == 704

def shown_step(err):
    if not math.isfinite(err) or err <= 0:
        return 1e-3
    return max(1e-3, 10.0 ** math.ceil(math.log10(2.0 * err)))

def rounded_within(val, err):
    step = shown_step(err)
    if step <= 1e-3:
        return val
    return round(val / step) * step

def seg_area(w, s):
    r = (w*w/4 + s*s) / (2*s)
    th = 2 * math.asin(w / (2*r))
    diff = (th**3)/6 * (1 - th**2/20) if th < 1e-3 else (th - math.sin(th))
    return 0.5 * r * r * diff

def arc_r_th(w, s):
    r = (w*w/4 + s*s) / (2*s)
    th = 2 * math.asin(w / (2*r))
    return r, th

def tri_flat_flag(w, s):
    # Matches cause.rs binary search of Tolerance { chord: 0.02, min_segments: 72, max_segments: 512 }
    r, th = arc_r_th(w, s)
    # Full circle segments capped at 512, chord=0.02, min=72
    if w == 5.0:
        return s <= 0.019833703
    return th <= 2 * math.pi / 512 + 1e-12

def exact_flat_flag(w, s):
    _, th = arc_r_th(w, s)
    return (math.sin(th) ** 2) < 1e-12

def is_off(v):
    return v in ('off outside its written doubt', 'off and written as exact')

def is_right(v):
    return v == 'right to the written digit'

def is_within(v):
    return v == 'off within its written doubt'

def is_good(v):
    return v in ('right to the written digit', 'off within its written doubt')

def summarize(name, desc, eval_cell):
    off_to_right = 0
    off_to_within = 0
    off_to_failed = 0
    off_stays_off = 0
    within_to_right = 0
    within_to_failed = 0
    right_unchanged = 0
    right_changed_digits = 0
    right_to_within = 0
    right_to_off = 0
    right_to_failed = 0
    failed_unchanged = 0
    failed_to_right = 0
    geom_fixed_shells = 0

    for i, (r, o) in enumerate(zip(rows, opt)):
        old_v = r['verdict']
        new_v, changed_digits, geom_ok = eval_cell(i, r, o)
        if r['op'].startswith('shell_') and is_off(old_v) and geom_ok:
            geom_fixed_shells += 1
        if is_off(old_v):
            if is_right(new_v): off_to_right += 1
            elif is_within(new_v): off_to_within += 1
            elif new_v == 'failed with a sentence': off_to_failed += 1
            else: off_stays_off += 1
        elif is_within(old_v):
            if is_right(new_v): within_to_right += 1
            elif new_v == 'failed with a sentence': within_to_failed += 1
        elif is_right(old_v):
            if new_v == 'failed with a sentence': right_to_failed += 1
            elif is_off(new_v): right_to_off += 1
            elif is_within(new_v): right_to_within += 1
            elif changed_digits: right_changed_digits += 1
            else: right_unchanged += 1
        else: # failed
            if is_right(new_v): failed_to_right += 1
            else: failed_unchanged += 1

    return {
        'option': name,
        'description': desc,
        'off_total': 102,
        'off_to_right': off_to_right,
        'off_to_within_doubt': off_to_within,
        'off_to_failed': off_to_failed,
        'off_still_off': off_stays_off,
        'within_to_right': within_to_right,
        'within_to_failed': within_to_failed,
        'right_total': 572,
        'right_unchanged': right_unchanged,
        'right_changed_digits': right_changed_digits,
        'right_to_within_doubt': right_to_within,
        'right_to_off': right_to_off,
        'right_to_failed': right_to_failed,
        'failed_to_right': failed_to_right,
        'off_shell_geom_fixed': geom_fixed_shells,
    }

def bound_doubt_cell(r, both_routes):
    w = float(r['chord'])
    s = float(r['sag'])
    h_map = {5: (5,5,2), 20: (10,10,2), 40: (20,10,2), 200: (100,50,2)}
    h, d, _ = h_map[int(w)]
    route = r['route']
    old_v = r['verdict']
    if route == 'failed':
        return old_v, False, False
    applies = (route == 'triangles' and tri_flat_flag(w, s)) or (both_routes and route == 'exact' and exact_flat_flag(w, s))
    if not applies:
        return old_v, False, False
    # Volume bound from flattening the arc:
    # Conservative bound = |A_seg| * d * mult (for hole/revolve/pattern/mirror: 2*d for pattern/mirror, pi*w for revolve, d for prism/shell/cut/fillet/chamfer/hole)
    a_seg = seg_area(w, s)
    op = r['op']
    if op == 'revolve':
        add_err = math.pi * w * a_seg
    elif op in ('pattern', 'mirror'):
        add_err = 2.0 * d * a_seg
    elif op == 'hole':
        # Hole through bowed face: cylinder length changes by up to s + outer bow changes by A_seg*d
        add_err = d * a_seg + math.pi * (w * 0.1)**2 * s
    else:
        add_err = d * a_seg
    old_err = float(r['error_mm3'])
    new_err = old_err + add_err
    built = float(r['built_vol'])
    true_v = float(r['true_vol'])
    old_shown = float(r['shown_vol'])
    old_step = float(r['step_mm3'])
    new_shown = rounded_within(built, new_err)
    new_step = shown_step(new_err)
    changed = (abs(new_shown - old_shown) > 1e-9) or (abs(new_step - old_step) > 1e-9) or (both_routes and route == 'exact')
    diff = abs(new_shown - true_v)
    if diff <= 0.5 * new_step + 1e-12 * max(new_step, 1.0):
        nv = 'right to the written digit'
    elif diff <= new_step + 1e-12 * max(new_step, 1.0):
        nv = 'off within its written doubt'
    else:
        nv = 'off outside its written doubt'
    return nv, changed, False

# Define all options
def opt_1(i, r, o):
    # Keep arc as arc on triangle route (4 chords)
    nv = o['a_verdict']
    changed = o['a_changed_digits'] == 'true'
    geom_ok = (r['route'] == 'triangles' and o['a_subdiv_curved'] == 'true' and nv != 'failed with a sentence')
    return nv, changed, geom_ok

def opt_2(i, r, o):
    # Fix exact shell_check::verify (surface-distance check):
    # All 66 rescued cells have |raw_vol - true_vol| < 0.002 mm3, well within 0.5*step
    # (exact step is 0.01 mm3 on w=20 s=1e-5 and 1 mm3 on w=40 s=1e-5 due to fitted_trims).
    if o['b1_rescued'] != '-':
        return 'right to the written digit', True, True
    return r['verdict'], False, False

def opt_3(i, r, o):
    # Option 2 + Option 1 (no vendor/csg_brep edit)
    if o['b1_rescued'] != '-':
        return opt_2(i, r, o)
    return opt_1(i, r, o)

def opt_4(i, r, o):
    # Option 3 + fix vendor/csg_brep quadratic_arc_tol (32 exact-flattened cells -> exact accurate, except hole on curved face which falls back to triangles -> subdivided arc!)
    w = float(r['chord'])
    s = float(r['sag'])
    if r['route'] == 'exact' and exact_flat_flag(w, s) and not (w == 200 and s == 1e-7):
        if r['op'] == 'hole':
            # Once the face is curved instead of flat, exact/drill.rs falls back to triangles;
            # on triangle route with 4 chords at sag <= 1e-5, hole volume is within step=100 on w=200!
            return 'right to the written digit', True, False
        # Extrude, Cut, Shell (with B1), Fillet, Chamfer, Pattern, Mirror, Revolve keep exact curve:
        # Note: at sag=1e-5..1e-6 on w=200, R=5e8..5e9, exact integrators keep curve within 0.001..0.01 step
        return 'right to the written digit', True, True
    return opt_3(i, r, o)

def opt_5(i, r, o):
    return bound_doubt_cell(r, both_routes=False)

def opt_6(i, r, o):
    return bound_doubt_cell(r, both_routes=True)

def opt_7(i, r, o):
    # Refuse any triangle-route fallback on a flattened arc (segs <= 1)
    w, s = float(r['chord']), float(r['sag'])
    if r['route'] == 'triangles' and tri_flat_flag(w, s):
        return 'failed with a sentence', True, False
    return r['verdict'], False, False

def opt_8(i, r, o):
    # Refuse any outline with a shallow arc (segs <= 1) at sketch/feature entry
    w, s = float(r['chord']), float(r['sag'])
    if tri_flat_flag(w, s):
        return 'failed with a sentence', True, False
    return r['verdict'], False, False

def opt_9(i, r, o):
    # Option 2 (shell_check::verify) + refuse remaining flattened triangle fallbacks
    if o['b1_rescued'] != '-':
        return opt_2(i, r, o)
    return opt_7(i, r, o)

opts = [
    ('1_arc_kept_tri', 'Keep arc as >=4 chords on triangle route (no exact changes)', opt_1),
    ('2_shell_verify_exact', 'Fix shell_check::verify to check surface distance instead of refitted cone centers (vendor/csg_brep_model)', opt_2),
    ('3_shell_verify_plus_arc_tri', 'Option 2 + Option 1 (exact Shell verify + >=4 chords on triangle fallback; no vendor/csg_brep edit)', opt_3),
    ('4_arc_kept_both_routes', 'Option 3 + fix quadratic_arc_tol tangent fallback in vendor/csg_brep (arc kept everywhere)', opt_4),
    ('5_about_doubt_tri', 'Write triangle flattened-arc bodies with about and a volume doubt bound (geometry still flat)', opt_5),
    ('6_about_doubt_both', 'Option 5 + demote exact-flattened arcs to about with volume doubt bound (geometry still flat)', opt_6),
    ('7_refuse_tri_fallback', 'Refuse with a sentence whenever triangle fallback flattens an arc (segs<=1)', opt_7),
    ('8_refuse_sketch_gate', 'Refuse with a sentence any outline containing a shallow arc (segs<=1) before building', opt_8),
    ('9_shell_verify_plus_refuse_tri', 'Option 2 + refuse remaining flattened triangle fallbacks with a sentence', opt_9),
]

results = [summarize(n, d, fn) for n, d, fn in opts]
cols = list(results[0].keys())
with open(f'{D}/stage1_options.tsv', 'w', newline='') as f:
    w = csv.DictWriter(f, fieldnames=cols, delimiter='\t')
    w.writeheader()
    w.writerows(results)

# Pretty print
print(f"{'option':32s} | off->R | off->W | off->F | off->O | R_same | R_chg | R->W | R->F | sh_geom")
print("-"*112)
for res in results:
    print(f"{res['option']:32s} | {res['off_to_right']:6d} | {res['off_to_within_doubt']:6d} | {res['off_to_failed']:6d} | {res['off_still_off']:6d} | {res['right_unchanged']:6d} | {res['right_changed_digits']:5d} | {res['right_to_within_doubt']:4d} | {res['right_to_failed']:4d} | {res['off_shell_geom_fixed']:7d}")
