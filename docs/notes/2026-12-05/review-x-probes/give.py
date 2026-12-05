# Review X step 2 on the bushing (Iso, Fit): every way of giving the axis and of not giving it.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
BORE, OUTER, RIM, TUBE, FLAT, EMPTY, HOLERIM, RIM45 = (548,505), (722,580), (710,600), (720,430), (500,560), (430,520), (583,393), (650,350)
def after(*pts): return ('after', pts)
def before(*pts): return ('before', pts)
CASES = {
  'after_bore': after(BORE), 'after_outer_cyl': after(OUTER), 'after_rim_edge': after(RIM), 'after_tube': after(TUBE),
  'after_rim45_edge': after(RIM45),
  'after_flat_then_bore': after(FLAT, BORE), 'after_empty_then_bore': after(EMPTY, BORE),
  'after_own_hole_rim': after(HOLERIM),
  'button_X': ('button', 'X axis'), 'button_Y': ('button', 'Y axis'), 'button_Z': ('button', 'Z axis'),
  'list_Z': ('list', 'Z'),
  'before_bore': before(BORE), 'before_rim_edge': before(RIM), 'before_flat': before(FLAT),
  'before_bore_and_outer': before(BORE, OUTER), 'before_own_hole_rim': before(HOLERIM),
}
def built(w):
    def ok():
        t = w.ui(); s = w.status() or ''
        if 'Building' in s or 'checking' in t: return None
        return s
    return w.until('an answer', ok)
only = sys.argv[1:] or list(CASES)
for name in only:
    how, arg = CASES[name]
    p = WORK/f'gv-{name}.solid'; p.write_text(json.dumps(d))
    try:
        with opened(p, 'gv-'+name) as w:
            w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
            said = []
            if how == 'before':
                for pt in arg: w.click(*pt, shift=True)
                said.append(('picked', w.status()))
            w.press('Circular Pattern'); built(w); said.append(('pressed', w.status()))
            if how == 'after':
                for pt in arg:
                    w.click(*pt); built(w); said.append((pt, w.status()))
            elif how == 'button':
                w.press(arg); built(w); said.append((arg, w.status()))
            elif how == 'list':
                w.press('Choose pattern axis'); print('   list:', menus(w)); w.menu(arg); built(w); said.append((arg, w.status()))
            waiting = 'Cancel Circular Pattern' in w.ui()
            rows = [b for b in w.buttons() if b.startswith('Circular Pattern ')]
            vol = w.exact() if rows and not waiting else None
            fl = fields(w.ui()); axis = fl[1][1] if rows and len(fl) > 1 else ''
            w.rc('grab', f'out={OUT}/gv-{name}.png')
            saved = ''
            if rows and not waiting:
                doc = w.save(); pat = doc['items'][-1]
                saved = (pat.get('pattern'), (pat.get('pick_names') or [None])[0] and pat['pick_names'][0]['description'])
            print(f'GIVE {name}: said={said} | waiting={waiting} rows={rows} volume={vol} axis_field={axis!r} saved={saved}', flush=True)
    except Exception as e:
        traceback.print_exc(); print('GIVE', name, 'PROBE ERROR', repr(e)[:300], flush=True)
