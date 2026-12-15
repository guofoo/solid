import sys, json, math, re; sys.path.insert(0, '.')
from d import *
from replay import base, size_put, SQ, CAP
def fmt(v):
    s = f'{v:.6f}'.rstrip('0').rstrip('.')
    return '0' if s in ('-0', '') else s
def parse(t):
    out = []
    for seg in t.split(';'):
        for part in seg.split('~'):
            part = part.strip()
            if part:
                x, y = part.split(','); out.append((float(x), float(y)))
    return out
def remap(t, f):
    """Apply f to every coordinate pair of a Corners text, keeping its separators."""
    return re.sub(r'(-?[\d.]+),(-?[\d.]+)', lambda m: ','.join(map(fmt, f(float(m[1]), float(m[2])))), t)
def rot(a, x, y):
    c, s = math.cos(a), math.sin(a); return (c*x - s*y, s*x + c*y)
def step(label, n_label, text):
    n = field(n_label); before = full(n)
    put(n, text)
    bar = status(); d = save(label)
    after = full(field(n_label))
    print(f'  {label}: typed {text!r}\n     before {before!r}\n     after  {after!r}\n     bar    {bar!r}', flush=True)
    return d, bar, after
def cons(d): s = sk(d); return s['constraints'], s.get('datums'), s['next_ids'], s.get('outlines')
def pts(d): return {p['id']: tuple(round(v, 7) + 0.0 for v in p['at']) for p in sk(d)['points']}
def ring3():
    with window('ring3'):
        base('line', None) if False else draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ, (0,0)); size_put('3'); press('Sketch Ring'); settle(); print('  ', status())
        p = rot(2*math.pi/3, 30, 10); pick(p)
        s0 = save('start'); t0 = full(field('Corners')); print('  copy field', t0)
        # (a) retype the shown text unchanged
        d, bar, after = step('same', 'Corners', t0)
        print('   same-bytes-as-start', (W.dir/'same.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        # (b) seed widened 40 -> 60 (x 50 -> 70), rotated by hand into the copy
        a = 2*math.pi/3
        def f(x, y):
            sx, sy = rot(-a, x, y)
            sx = 70. if abs(sx-50) < 1e-3 else sx
            return rot(a, sx, sy)
        t1 = remap(t0, f)
        d, bar, after = step('wide', 'Corners', t1)
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
        # (c) the same change by a dimension on the copy's side, for comparison
def ring3_dim():
    with window('ring3-dim'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ, (0,0)); size_put('3'); press('Sketch Ring'); settle()
        p = rot(2*math.pi/3, 30, 10); pick(p); save('start')
        press('Dimension'); settle(); put(fields()[-1][0], 60); print('  dim bar', status())
        d = save('dim'); pick(rot(2*math.pi/3, 30, 10)); print('  dim corners', full(field('Corners')), pts(d))
def slanted_mirror():
    # A Line rectangle mirrored about a slanted centreline: the copy's corners are not exact at six decimals.
    with window('slant'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        draw('Centreline', (0,0), (-30,40))
        pick(*SQ, (-15,20)); press('Sketch Mirror'); settle(); print('  ', status())
        s0 = save('start')
        sk0 = sk(s0); P = {p['id']: p['at'] for p in sk0['points']}
        print('  points', P)
        # copy of the bottom side midpoint: reflect (30,10) across the line through origin with direction (-3,4)/5
        ux, uy = -0.6, 0.8
        def refl(x, y):
            d = x*ux + y*uy; return (2*d*ux - x, 2*d*uy - y)
        pick(refl(30, 10)); t0 = full(field('Corners')); print('  copy field', t0)
        d, bar, after = step('same', 'Corners', t0)
        print('   same-bytes-as-start', (W.dir/'same.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        def f(x, y):
            sx, sy = refl(x, y)
            sx = 70. if abs(sx-50) < 1e-3 else sx
            return refl(sx, sy)
        d, bar, after = step('wide', 'Corners', remap(t0, f))
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
DIMT = '-8.660254,-5; -38.660254,46.961524; -55.980762,36.961524; -25.980762,-15'
def ring3_exact(which='trial'):
    with window('ring3-exact', which):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ, (0,0)); size_put('3'); press('Sketch Ring'); settle()
        pick(rot(2*math.pi/3, 30, 10)); s0 = save('start')
        d, bar, after = step('dimtuple', 'Corners', DIMT)
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
        # the seed of the same ring: exact figures
        pick((30,10)); d, bar, after = step('seed', 'Corners', '0,10; 60,10; 60,30; 0,30')
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
def ring3_exact_before(): ring3_exact('before')


def triangle(which='trial'):
    with window('triangle', which):
        draw('Line', (0,0),(40,0),(20,34),'return')
        pick((20,0),(30,17)); press('Equal'); settle(); print('  ', status())
        pick((30,17),(10,17)); press('Equal'); settle(); print('  ', status())
        pick((20,0)); s0 = save('start'); t0 = full(field('Corners')); print('  field', t0, '| constraints', [c['type'] for c in sk(s0)['constraints']])
        t1 = remap(t0, lambda x, y: (1.5*x, 1.5*y))
        d, bar, after = step('scaled', 'Corners', t1)
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
def triangle_before(): triangle('before')

def triangle_dim():
    with window('triangle-dim'):
        draw('Line', (0,0),(40,0),(20,34),'return')
        pick((20,0),(30,17)); press('Equal'); settle()
        pick((30,17),(10,17)); press('Equal'); settle()
        pick((20,0)); save('start'); press('Dimension'); settle(); put(fields()[-1][0], 60)
        print('  dim bar', status()); d = save('dim'); pick((30,0)); print('  corners', full(field('Corners')), pts(d))
def slanted_slot(which='trial'):
    with window('slanted-slot', which):
        ax, ay = math.cos(math.pi/6), math.sin(math.pi/6)
        a = (10, 10); b = (10+40*ax, 10+40*ay); w = (b[0]-6*ay, b[1]+6*ax)
        draw('Slot', a, b, w); print('  ', status())
        side = (10+20*ax+6*ay, 10+20*ay-6*ax)
        pick(side); s0 = save('start'); t0 = full(field('Corners')); print('  field', t0, '| constraints', [c['type'] for c in sk(s0)['constraints']])
        d, bar, after = step('moved', 'Corners', remap(t0, lambda x, y: (x+10, y)))
        print('   constraints kept', cons(d) == cons(s0), '| points', pts(d))
def slanted_slot_before(): slanted_slot('before')

def through(which='trial'):
    with window('through', which):
        draw('Slot', (10,20),(50,20),(50,26)); pick((30,14)); s0 = save('start')
        t0 = full(field('Corners')); print('  field', t0)
        tries = [('radius', '10,14; 50,14; 56.4,20 ~ 50,26; 10,26; 4,20 ~ 10,14'),
                 ('flipped', '10,14; 50,14; 44,20 ~ 50,26; 10,26; 4,20 ~ 10,14'),
                 ('sub', '10,14; 50,14; 56.0000004,20 ~ 50,26; 10,26; 4,20 ~ 10,14'),
                 ('over', '10,14; 50,14; 56.0000006,20 ~ 50,26; 10,26; 4,20 ~ 10,14'),
                 ('vertex', '10,14; 60.0000004,14; 66.0000004,20 ~ 60.0000004,26; 10,26; 4,20 ~ 10,14'),
                 ('offaxis', '10,14; 50,14; 55.9,21.1 ~ 50,26; 10,26; 4,20 ~ 10,14')]
        for label, t in tries:
            d, bar, after = step(label, 'Corners', t)
            s = sk(d)
            print('     constraints kept', cons(d) == cons(s0), '| same as start', (W.dir/(label+'.solid')).read_bytes() == (W.dir/'start.solid').read_bytes(),
                  '| arcs', [(c['id'], c.get('through'), c['clockwise']) for c in s['curves'] if c['type']=='arc'], '| points', pts(d))
            if (W.dir/(label+'.solid')).read_bytes() != (W.dir/'start.solid').read_bytes():
                press('Undo'); settle(); u = save(label+'-undo'); print('     undo to start', (W.dir/(label+'-undo.solid')).read_bytes() == (W.dir/'start.solid').read_bytes())
            pick((30,14))
def through_before(): through('before')

def check(d, s0, label):
    print('     constraints/datums/ids/outlines kept', cons(d) == cons(s0), '| points', pts(d), flush=True)
def undo_to(label):
    press('Undo'); settle(); save(label+'-undo')
    print('     undo to start', (W.dir/(label+'-undo.solid')).read_bytes() == (W.dir/'start.solid').read_bytes(), flush=True)
def twokinds():
    # one slot seed with an Offset copy and a Mirror copy; Corners on the seed
    with window('twokinds'):
        draw('Slot', (10,20),(50,20),(50,26))
        pick(*CAP); size_put('5'); press('Offset'); settle(); print('  ', status())
        draw('Centreline', (0,0),(0,60)); pick(*CAP, (0,45)); press('Sketch Mirror'); settle(); print('  ', status())
        pick((30,14)); s0 = save('start'); print('  seed field', full(field('Corners')))
        d, bar, after = step('wide', 'Corners', '10,14; 70,14; 76,20 ~ 70,26; 10,26; 4,20 ~ 10,14'); check(d, s0, 'wide')
        for l, p in [('offset copy', (40,9)), ('mirror copy', (-30,14))]:
            pick(p); print('     ', l, full(field('Corners')))
        undo_to('wide')
def copyofcopy():
    with window('copyofcopy'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        draw('Centreline', (0,0),(0,60)); pick(*SQ, (0,45)); press('Sketch Mirror'); settle(); print('  ', status())
        M = [(-x, y) for x, y in SQ]
        pick(*M); size_put('2, 45, Y'); press('Sketch Row'); settle(); print('  ', status())
        pick((-30,55)); s0 = save('start'); t0 = full(field('Corners')); print('  row-of-mirror field', t0)
        d, bar, after = step('wide', 'Corners', remap(t0, lambda x, y: (-70. if x == -50 else x, y))); check(d, s0, 'wide')
        for l, p in [('seed', (30,10)), ('mirror', (-30,10))]:
            pick(p); print('     ', l, full(field('Corners')))
        undo_to('wide')
def row2():
    with window('row2'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 60, X'); press('Sketch Row'); settle(); print('  ', status())
        pick((90,10)); t = ui(); print('  ', [l.strip() for l in t.splitlines() if 'Second' in l or 'Count' in l])
        remote('ui', 'act', 'q=role=check_box name="Second direction"', 'toggle', 'wait=1'); settle()
        print('  ', [l.strip()[:90] for l in ui().splitlines() if 'text_field' in l][:8])
        flds = fields(); print('  ', [(n, v) for n, _, v in flds])
        # the fields after the toggle: Count, Spacing, Direction, Count 2, Spacing 2 (by order)
        names = [l for l in ui().splitlines()]
        idx = [i for i, (n, line, v) in enumerate(flds)]
        put(flds[3][0], '2', enter=False); put(flds[4][0], '40', enter=False)
        press('Apply Row'); settle(); print('  ', status())
        s0 = save('start'); print('  outlines', len(sk(s0)['outlines']))
        pick((90,50)); t0 = full(field('Corners')); print('  diagonal copy field', t0)
        d, bar, after = step('wide', 'Corners', remap(t0, lambda x, y: (x+20 if x == 110 else x, y))); check(d, s0, 'wide')
        for l, p in [('seed', (30,10)), ('x copy', (90,10)), ('y copy', (30,50))]:
            pick(p); print('     ', l, full(field('Corners')))
        undo_to('wide')
def twofillets():
    with window('twofillets'):
        draw('Rectangle', (10,10),(50,30))
        pick((50,30)); size_put('5'); press('Sketch Fillet'); settle()
        pick((10,10)); size_put('5'); press('Sketch Fillet'); settle(); print('  ', status())
        pick((30,30)); s0 = save('start'); t0 = full(field('Corners')); print('  field', t0)
        d, bar, after = step('wide', 'Corners', remap(t0, lambda x, y: (x+20 if x >= 45 else x, y))); check(d, s0, 'wide')
        undo_to('wide')
def arcfillet():
    # a Path with an arc end (half a slot) and a Sketch Fillet on a sharp corner
    with window('arcfillet'):
        draw('Path', (10,10),(50,10),'arc',(50,30),(60,20),(10,30),(10,10)); print('  ', status())
        pick((10,30)); size_put('4'); press('Sketch Fillet'); settle(); print('  ', status())
        pick((30,10)); s0 = save('start'); t0 = full(field('Corners')); print('  field', t0)
        d, bar, after = step('wide', 'Corners', remap(t0, lambda x, y: (x+20 if x >= 49.9 else x, y))); check(d, s0, 'wide')
        undo_to('wide')
def dimseed():
    with window('dimseed'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick((30,10)); press('Dimension'); settle(); print('  ', status())
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle(); print('  ', status())
        pick((30,55)); s0 = save('start'); t0 = full(field('Corners')); print('  copy field', t0)
        d, bar, after = step('wide', 'Corners', '10,55; 70,55; 70,75; 10,75'); check(d, s0, 'wide')
        print('     same bytes', (W.dir/'wide.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        d, bar, after = step('taller', 'Corners', '10,55; 50,55; 50,85; 10,85'); check(d, s0, 'taller')
        undo_to('taller')
def originseed():
    with window('originseed'):
        draw('Rectangle', (0,0),(40,20)); print('  ', status())
        pick((20,0),(40,10),(20,20),(0,10)); size_put('2, 45, Y'); press('Sketch Row'); settle(); print('  ', status())
        pick((20,45)); s0 = save('start'); t0 = full(field('Corners')); print('  copy field', t0)
        d, bar, after = step('shift', 'Corners', '10,45; 50,45; 50,65; 10,65'); check(d, s0, 'shift')
        print('     same bytes', (W.dir/'shift.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        d, bar, after = step('wide', 'Corners', '0,45; 60,45; 60,65; 0,65'); check(d, s0, 'wide')
        undo_to('wide')
def overseed():
    with window('overseed'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,55)); s0 = save('start')
        d, bar, after = step('onto', 'Corners', '10,10; 50,10; 50,30; 10,30'); check(d, s0, 'onto')
        print('     same bytes', (W.dir/'onto.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        if (W.dir/'onto.solid').read_bytes() != (W.dir/'start.solid').read_bytes(): undo_to('onto')
        pick(*SQ[:0] or [(30,10)])
    with window('overseed-offset'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); s0 = save('start')
        d, bar, after = step('onto', 'Corners', '10,10; 50,10; 50,30; 10,30'); check(d, s0, 'onto')
        print('     same bytes', (W.dir/'onto.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        if (W.dir/'onto.solid').read_bytes() != (W.dir/'start.solid').read_bytes(): undo_to('onto')
def shared():
    with window('shared'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        draw('Line', (50,30),(70,30),(70,50),(50,50),(50,30)); print('  ', status())
        pick((30,10)); s0 = save('start'); print('  A', full(field('Corners')), '| constraints', [c['type'] for c in sk(s0)['constraints']])
        pick((60,50)); print('  B', full(field('Corners')))
        pick((30,10)); d, bar, after = step('wide', 'Corners', '10,10; 60,10; 60,30; 10,30'); check(d, s0, 'wide')
        pick((60,50)); print('     B now', full(field('Corners')))
        undo_to('wide')
def edgecount():
    with window('edgecount'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,55)); s0 = save('start')
        d, bar, after = step('five', 'Corners', '10,55; 50,55; 50,75; 30,80; 10,75'); check(d, s0, 'five')
        print('     same bytes', (W.dir/'five.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
        d, bar, after = step('arc', 'Corners', '10,55; 50,55; 60,65 ~ 50,75; 10,75'); check(d, s0, 'arc')
        print('     same bytes', (W.dir/'arc.solid').read_bytes() == (W.dir/'start.solid').read_bytes())
    with window('slot-origin'):
        draw('Slot', (0,0),(40,0),(40,6)); pick((20,6)); s0 = save('start')
        d, bar, after = step('shift', 'Corners', '10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6'); check(d, s0, 'shift')
        print('     same bytes', (W.dir/'shift.solid').read_bytes() == (W.dir/'start.solid').read_bytes())

def edgecount_before():
    with window('edgecount', 'before'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,55)); s0 = save('start')
        d, bar, after = step('five', 'Corners', '10,55; 50,55; 50,75; 30,80; 10,75'); check(d, s0, 'five')
        print('     patterns', sk(d).get('patterns'))
def edgeseed(which='trial'):
    with window('edgeseed', which):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,10)); s0 = save('start')
        d, bar, after = step('five', 'Corners', '10,10; 50,10; 50,30; 30,35; 10,30'); check(d, s0, 'five')
        print('     patterns', sk(d).get('patterns'), '| outlines', sk(d)['outlines'])
def edgeseed_before(): edgeseed('before')
def offset_flip(which='trial'):
    for label, t, dim in [('w38', '11,5; 49,5; 49,35; 11,35', 38), ('w44', '8,5; 52,5; 52,35; 8,35', 44)]:
        with window('offset-flip-'+label, which):
            draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
            pick(*SQ); size_put('5'); press('Offset'); settle()
            pick((30,5)); s0 = save('start'); print('  copy field', full(field('Corners')))
            d, bar, after = step(label, 'Corners', t); check(d, s0, label)
            pick((30,10)) if False else None
        with window('offset-flip-'+label+'-dim', which):
            draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
            pick(*SQ); size_put('5'); press('Offset'); settle()
            pick((30,5)); save('start'); press('Dimension'); settle(); put(fields()[-1][0], dim)
            print('  dim bar', status()); d = save('dim'); print('  dim points', pts(d))
def shared2():
    with window('shared2'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        draw('Line', (50,30),(70,30),(70,50),(50,50),(50,30))
        pick((30,10)); s0 = save('start')
        d, bar, after = step('wide', 'Corners', '10,10; 60,10; 60,30; 10,30'); check(d, s0, 'wide')
        print('     outlines', sk(d)['outlines'], 'curves', sk(d)['curves'])
        undo_to('wide')
    with window('shared2-dim'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        draw('Line', (50,30),(70,30),(70,50),(50,50),(50,30))
        pick((30,10)); save('start'); press('Dimension'); settle(); put(fields()[-1][0], 50)
        print('  dim bar', status()); d = save('dim'); print('  dim points', pts(d))

def offset_flip_more():
    with window('offset-flip-w38-before', 'before'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); s0 = save('start')
        d, bar, after = step('w38', 'Corners', '11,5; 49,5; 49,35; 11,35'); check(d, s0, 'w38')
    with window('offset-flip-w40-dim'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); save('start'); press('Dimension'); settle(); put(fields()[-1][0], 40)
        print('  dim bar', status()); d = save('dim'); print('  dim points', pts(d))
    with window('offset-flip-w38-trial-more'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); s0 = save('start')
        d, bar, after = step('w38', 'Corners', '11,5; 49,5; 49,35; 11,35'); check(d, s0, 'w38')
        for i in (2, 3):
            d, bar, after = step('w38-%d' % i, 'Corners', '11,5; 49,5; 49,35; 11,35')
        print('   r1=r2=r3', (W.dir/'w38.solid').read_bytes() == (W.dir/'w38-2.solid').read_bytes() == (W.dir/'w38-3.solid').read_bytes())
        pick((30,10)); print('   seed field', full(field('Corners')))
        print('   outline note', [l.strip() for l in ui().splitlines() if 'closed outline' in l or 'overlap' in l.lower()])
        undo_to('w38')

def flips():
    with window('row-far'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,55)); s0 = save('start')
        d, bar, after = step('far', 'Corners', '10,-100; 50,-100; 50,-80; 10,-80'); check(d, s0, 'far')
    with window('slot-offset-r1'):
        draw('Slot', (10,20),(50,20),(50,26))
        pick(*CAP); size_put('5'); press('Offset'); settle()
        pick((30,9)); s0 = save('start'); print('  copy field', full(field('Corners')), [ (c['type'], c.get('value')) for c in sk(s0)['constraints']])
        d, bar, after = step('r1', 'Corners', '10,19; 50,19; 51,20 ~ 50,21; 10,21; 9,20 ~ 10,19'); check(d, s0, 'r1')
        pick((30,14)) 
    with window('slot-offset-r1-dim'):
        draw('Slot', (10,20),(50,20),(50,26))
        pick(*CAP); size_put('5'); press('Offset'); settle()
        pick((61,20)); save('start'); print('  picked', status()); press('Dimension'); settle(); print('  dim placed', status(), [v for n,l,v in fields()])
        put(fields()[-1][0], 1); print('  dim bar', status()); d = save('dim'); print('  dim points', pts(d))

def offset_move():
    with window('offset-move'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); s0 = save('start'); print('  copy field', full(field('Corners')))
        d, bar, after = step('moved', 'Corners', '35,5; 85,5; 85,35; 35,35'); check(d, s0, 'moved')
        print('   outline note', [l.strip()[:90] for l in ui().splitlines() if 'outline' in l.lower() and 'static_text' in l])
        undo_to('moved')

def offset_move_before():
    with window('offset-move', 'before'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,5)); s0 = save('start')
        d, bar, after = step('moved', 'Corners', '35,5; 85,5; 85,35; 35,35'); check(d, s0, 'moved')
    with window('offset-move-seed'):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return')
        pick(*SQ); size_put('5'); press('Offset'); settle()
        pick((30,10)); s0 = save('start')
        d, bar, after = step('moved', 'Corners', '40,10; 80,10; 80,30; 40,30'); check(d, s0, 'moved')
if __name__ == '__main__':
    for n in sys.argv[1:]:
        print(n, flush=True)
        try: globals()[n]()
        except Exception as e: print('  ERROR', n, repr(e)[:800], flush=True)
