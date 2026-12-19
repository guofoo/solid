from driver import *
import traceback, copy, signal
def stop(signum, frame): raise KeyboardInterrupt
signal.signal(signal.SIGTERM, stop)
NEW = R / 'tracebin'
OLD = Path('/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/old/target/release')

def box(id, pos):
    return {"id": id, "name": "Box 1", "position": pos, "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": True,
            "shape": {"type": "box", "width": 5.0, "height": 5.0, "depth": 5.0}}

def fillet(id, src, radius):
    return {"id": id, "name": "Fillet 1", "fillet": {"source": src, "radius": radius, "edges": []}, "suppressed": False,
            "position": [0, 0, 0], "rotation": [0, 0, 0], "color": [1, 2, 3], "visible": True}

def doc(kind):
    if kind == 'boxfile':
        return json.loads((R / 'fixtures/box.solid.unchecked').read_bytes()), 'Sketch 3'
    if kind.startswith('stair'):
        d = json.loads(STAIR.read_bytes())
        d['items'].append(box(12, [400.0, 300.0, 0.0])); d['next_id'] = 13
        return d, 'Sketch 4'
    d = json.loads(GUIDE.read_bytes())
    if kind == 'plain': return d, 'Sketch 3'
    i = next(k for k, it in enumerate(d['items']) if it['name'] == 'Sketch 3')
    r = {'fails': 200.0, 'holds': 1.0}[kind]
    d['items'][i:i] = [box(8, [150, 80, 0]), fillet(9, 8, r)]
    d['next_id'] = 10
    return d, 'Sketch 3'

def count(w):
    t = w.sink.read_text(errors='replace')
    return sum(1 for l in t.splitlines() if (' nested rev=' in l) and (l.startswith('BW ') or l.startswith('BS '))), \
           sum(1 for l in t.splitlines() if (' root rev=' in l) and (l.startswith('BW ') or l.startswith('BS ')))

def one(kind, which):
    d, sketch = doc(kind)
    with W('jobs-' + kind + '-' + which + ('-again' if os.environ.get('AGAIN') else ''), d, binary=str(NEW if which == 'new' else OLD)) as w:
        w.settled_tree()
        base = worker_ns(w)
        worker_done(w, base, least=0.3e9)
        w.row(sketch); w.settled_tree()
        before = count(w)
        w.press('Edit Sketch')
        first = w.dump('pressed')
        at_press = count(w)
        wait(w.inside, lambda v: v, 'Finish Sketch')
        w.dump('open')
        after = count(w)
        lines = [l for l in w.sink.read_text(errors='replace').splitlines() if ' rev=' in l and l[:3] in ('BW ', 'BS ')]
        say('JOBWIN', kind, which, 'before (nested, root)', before, 'at press', at_press, 'once open', after, 'first bar:', first[:70])
        for l in lines: say('   ', l[:200])
        if os.environ.get('AGAIN'):
            w.press('Finish Sketch'); w.settled_tree()
            worker_done(w, worker_ns(w), least=0.0)
            w.row(sketch); w.settled_tree()
            b2 = count(w); w.press('Edit Sketch'); f2 = w.dump('pressed2'); a2 = count(w)
            wait(w.inside, lambda v: v, 'Finish Sketch again')
            say('JOBWIN2', kind, which, 'second opening before', b2, 'at press', a2, 'first bar:', f2[:70])

if __name__ == '__main__':
    for t in sys.argv[1:]:
        try: one(*t.split(':'))
        except Exception: traceback.print_exc(); say('JOBFAIL', t)
