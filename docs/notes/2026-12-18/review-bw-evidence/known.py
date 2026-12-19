from driver import *
import traceback, signal, copy, stat
import routes, replay
from bs import make, run_trial, saving, data, replace_field, click, enter
def stop(signum, frame): raise KeyboardInterrupt
signal.signal(signal.SIGTERM, stop)

class NW(W):
    """A window whose file name and folder are chosen (the driver fixes part.solid)."""
    def __init__(self, folder, fname, src, width=1320):
        self.bin = B
        self.run = R / 'w' / folder
        assert not self.run.exists(), self.run
        self.run.mkdir(parents=True)
        for sub in ('data', 'locks'):
            (self.run / sub).mkdir()
        self.path = self.run / fname
        self.path.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(src, (dict, list)):
            self.path.write_text(json.dumps(src))
        else:
            shutil.copyfile(src, self.path)
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW=f'{width}x900@1',
                   SOLID_DATA_DIR=str(self.run / 'data'), SOLID_LOCK_DIR=str(self.run / 'locks'), MAKEPAD_CPU_CORES='4')
        self.sink = self.run / 'app.log'
        with self.sink.open('w') as f:
            self.p = subprocess.Popen([self.bin / 'solid', '--remote', str(self.path)], env=env, stdout=f, stderr=f)
        self.pid = self.p.pid
        try:
            wait(lambda: self.sink.read_text(errors='replace'), lambda t: f'[makepad-remote] pid={self.pid} ' in t, 'own remote pid')
        except BaseException:
            self.quit(); raise
        say('START', folder, 'pid', self.pid, 'width', width, 'bin', self.bin, 'pathlen', len(str(self.path)))

def save_escape(w, guide):
    """BS's Cmd-S then Escape while the request waits; returns the bar when Save has ended."""
    w.settled_tree()
    if guide:
        w.row('Extrude 1'); replace_field(w, '20', '22'); w.key('KeyJ', 'k=down')
    request(w, 'Sketch 3' if guide else 'Sketch 4')
    b = w.dump('ask'); assert 'Checking support' in b, b
    w.rc('key', 'c=KeyS', 'logo=1', 'wait=0'); w.rc('key', 'c=Escape', 'wait=1')
    w.dump('instant')
    if guide: w.key('KeyJ', 'k=up')
    w.settled_tree()
    if not guide: wait(lambda: readout(w), lambda a: a and 'updating' not in a[0], 'stair readout')
    wait(w.bar, lambda b: 'Saving' not in b, 'end of save')
    b = w.dump('later'); w.grab('later')
    return b

def failsave(width, deep):
    # The folder made read-only after opening, so Save fails with its reason.
    folder = 'failsave-' + str(width) + ('-' + 'Factory mezzanine east handrail assembly third flight drawing 2026 December revised' if deep else '')
    with NW(folder, 'ro/part.solid', STAIR, width=width) as w:
        w.settled_tree()
        before = digest(w.path)
        os.chmod(w.path.parent, 0o555)
        try:
            b = save_escape(w, False)
        finally:
            os.chmod(w.path.parent, 0o755)
        say('FAILSAVE', width, len(str(w.path)), 'BAR:', b, 'same file', digest(w.path) == before, 'inside', w.inside())

def oddname(width, fname, folder):
    with NW(folder, fname, STAIR, width=width) as w:
        b = save_escape(w, False)
        say('ODDNAME', width, len(str(w.path)), repr(fname), 'BAR:', b, 'same', digest(w.path) == digest(STAIR), 'inside', w.inside())

def longpath(width, n, guide):
    src = GUIDE if guide else STAIR
    tag = ('next0' if guide else 'step0') + ' Factory mezzanine east handrail assembly third flight drawing 2026 December revised'
    if n == 204: tag += ' after site measurement'
    extra = n - len(str(R / 'w' / tag / 'part.solid'))
    assert extra >= 0
    tag = 'r' * extra + tag
    with W(tag, src, width=width) as w:
        assert len(str(w.path)) == n
        b = save_escape(w, guide)
        height = data(w.path)['items'][1]['extrude']['height']
        say('LONGPATH', width, n, guide, 'BAR:', b, 'height', height, 'same', digest(w.path) == digest(src), 'inside', w.inside())

def box():
    with W('visible-box', R / 'fixtures/box.solid.unchecked') as w:
        for label in ('first', 'second'):
            w.settled_tree(); w.row('Sketch 3'); w.dump(label + '-selected')
            w.press('Edit Sketch'); b = w.dump(label)
            say('BOXOPEN', label, b[:80])
            wait(w.inside, lambda v: v, 'Finish Sketch')
            if label == 'first': w.press('Finish Sketch')
        click(w, 825, 519); click(w, 822, 586); w.press('Release Reference'); w.dump('release'); w.press('Finish Sketch')
        s = sketch_of(w.save_doc(), 'Sketch 3')
        w.row('Extrude 3'); w.settled_tree()
        v = [n.get('name') for n in w.nodes() if n['role'] == 'static_text' and 'volume' in (n.get('name') or '')]
        say('BOX', s['points'][1], s['part_curves'], s['constraints'][-1], v)


def held(kind):
    # A press, a drag or a key held across the answer stays the part's until its release.
    with W('held2-' + kind, STAIR, width=1000) as w:
        w.settled_tree()
        base = request(w)
        assert 'Checking support' in w.dump('ask')
        x, y = 600, 500
        if kind == 'press':
            w.mouse('move', x, y); w.mouse('down', x, y)
        elif kind == 'drag':
            w.mouse('move', x, y); w.mouse('down', x, y); w.mouse('move', x + 40, y + 30)
        elif kind == 'key':
            w.key('KeyJ', 'k=down')
        worker_done(w, base)
        held_inside = w.inside()
        b = w.dump('answered-held')
        if kind == 'drag': w.mouse('move', x + 80, y + 60)
        if kind in ('press', 'drag'): w.mouse('up', x + (80 if kind == 'drag' else 0), y + (60 if kind == 'drag' else 0))
        else: w.key('KeyJ', 'k=up')
        wait(lambda: (w.inside(), w.bar()), lambda v: v[0] or 'Edit Sketch cancelled' in v[1], 'opening or the end after release')
        a = w.dump('released')
        if w.inside(): w.press('Finish Sketch')
        doc = w.save_doc()
        say('HELD', kind, 'inside while held', held_inside, 'bar held:', b[:80], 'after release:', a[:60], 'same bytes', digest(w.path) == digest(STAIR))

def ended():
    # An ended request never opens later; the window answers while it waits.
    with W('ended', STAIR, width=1000) as w:
        w.settled_tree()
        base = request(w)
        assert 'Checking support' in w.dump('ask')
        w.mouse('scroll', 600, 500, 'dy=80')
        z = w.dump('scrolled')
        w.key('Escape')
        e = w.dump('escaped')
        worker_done(w, base)
        seen = [w.inside() for _ in range(10)]
        last = w.dump('later')
        say('ENDED', 'scroll answered:', z[:80], '| after Escape:', e[:80], '| inside later', any(seen), '| bar later:', last[:80])

FACE = TREE / 'docs/notes/2026-12-05/review-t-work/face-click.solid'
def face_doc():
    text = FACE.read_text().replace('"next_id": 3', '"next_id": 4').replace('"body":1', '"body":3')
    text = text.replace('"position": [0.0, 5.0, 0.0]', '"position": [0.0, 0.0, 0.0]', 1)
    text = text.replace('"id": 2,\n      "name": "Sketch 1"', '"id":3,"name":"Fillet 1","fillet":{"source":1,"radius":20.0,"edges":[[0,5,30]]},"suppressed":false,"position":[0,5,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},{"id": 2, "name": "Sketch 1"')
    d = json.loads(text)
    assert [i['name'] for i in d['items']] == ['Box 1', 'Fillet 1', 'Sketch 1'], [i['name'] for i in d['items']]
    return d

def facefail(end, binary=None):
    tag = 'facefail-' + end + ('-main' if binary else '')
    with W(tag, face_doc(), binary=binary) as w:
        w.settled_tree()
        w.dump('loaded')
        w.row('Box 1'); w.dump('box')
        replace_field(w, '60', '70')
        w.dump('changed')
        if end != 'none':
            w.row('Sketch 1'); base = worker_ns(w); w.press('Edit Sketch')
            b = w.dump('asked')
            if w.inside():
                say('FACEFAIL', tag, 'opened at once (no wait):', b[:80])
                w.press('Finish Sketch')
            elif end == 'escape': w.key('Escape')
            elif end == 'select': w.row('Box 1')
            w.dump('ended')
            wait(w.bar, lambda s: 'Fillet 1 failed' in s or 'failed' in s, 'failure notice')
            worker_done(w, base)
            w.dump('recovered')
        w.row('Sketch 1'); w.press('Edit Sketch')
        w.dump('again')
        wait(w.inside, lambda v: v, 'Finish Sketch')
        w.dump('open'); w.grab('open')
        rows = [n for n in w.buttons() if n and 'Point on' in n]
        say('FACEROWS', rows, [n for n in w.buttons() if n and ('reference' in n.lower() or 'mm' in n)][:10])
        w.row(rows[0].split(' (')[0])
        w.dump('picked')
        w.press('Release Reference'); w.dump('released')
        w.press('Finish Sketch')
        doc = w.save_doc()
        s = sketch_of(doc, 'Sketch 1')
        say('FACESAVED', tag, 'depth', next(i for i in doc['items'] if i['name'] == 'Box 1')['shape'], 'points', s['points'][:2], 'part_curves', s.get('part_curves'))

def task(t):
    k, rest = t.split(':', 1)
    if k in ('guide', 'diam', 'stair'):
        routes.run(k, rest, 'k')
    elif k == 'double':
        width, case = rest.split('-', 1)
        with W('double-' + rest, STAIR, width=int(width)) as w: replay.run(w, case)
    elif k == 'save':
        saving(rest)
    elif k == 'again':
        run_trial('again', *rest.split('-'))
    elif k == 'path':
        width, n, which = rest.split('-')
        longpath(int(width), int(n), which == 'guide')
    elif k == 'held':
        held(rest)
    elif k == 'ended':
        ended()
    elif k == 'facefail':
        facefail(*rest.split('@')) if '@' in rest else facefail(rest)
    elif k == 'box':
        box()
    elif k == 'failsave':
        width, deep = rest.split('-')
        failsave(int(width), deep == 'deep')
    elif k == 'oddname':
        width, which = rest.split('-')
        names = {
            'long': ('Factory_mezzanine_east_handrail_assembly_third_flight_drawing_2026_December_revised_after_site_measurement_v2.solid', 'oddname-long-' + width),
            'multi': ('Treppengeländer_Ostseite_Zwischengeschoss_dritter_Lauf_überarbeitet_階段手すり東側中二階第三階段改訂版.solid', 'oddname-multi-' + width),
            'multidir': ('part.solid', 'oddname-multidir-' + width + '-Treppengeländer Ostseite Zwischengeschoss dritter Lauf überarbeitet 階段手すり東側中二階第三階段改訂版 Größe'),
        }
        fname, folder = names[which]
        oddname(int(width), fname, folder)
    else:
        raise ValueError(t)

if __name__ == '__main__':
    failed = []
    for t in sys.argv[1:]:
        say('TASK', t)
        try:
            task(t)
            say('TASKDONE', t)
        except Exception:
            failed.append(t); traceback.print_exc()
            say('TASKFAIL', t, traceback.format_exc().splitlines()[-1])
    say('failed', failed)
