"""Review BO's driver for one hidden window started by hand. Reads every text whole (json=1).
Usage: python3 r.py PID command [args]"""
import subprocess as sp, time, re, json, sys
from pathlib import Path

TREE = Path('/Users/edwardtan/git/solid-new/.worktrees/new/port1')
import os
BIN = Path(os.environ.get('REVIEW_APP_DIR', str(TREE / 'target/release')))
RC = TREE / 'target/release' / 'solid-remote'
HANG = int((TREE / 'tools/gate/hang-seconds').read_text())
BUSY = re.compile(r'checking exact|building|updating|solving|preparing|\(checking\)|Checking|Saving|Finding|Waiting', re.I)
FORBIDDEN = ['Open', 'Import STEP', 'Save As', 'Export STL', 'Export STEP', 'New', 'Recent']
NUMBAD = re.compile(r'(?<![\w.])[-−]0(?![.\d])|\d[eE][-+]?\d|\d\.\d{7,}|−')


def until(func, what):
    deadline = time.monotonic() + HANG
    while time.monotonic() < deadline:
        r = func()
        if r:
            return r
    raise AssertionError('waiting for ' + what)


class W:
    def __init__(self, pid):
        self.pid = str(pid)

    def rc(self, *args):
        p = sp.run([str(RC), self.pid, *args], text=True, capture_output=True, timeout=HANG)
        out = p.stdout + p.stderr
        if p.returncode and args[0] != 'quit':
            raise ValueError(f'{args}: {out}')
        return out

    def nodes(self, role=None):
        args = ['ui', 'find', 'json=1'] + ([f'role={role}'] if role else [])
        out = self.rc(*args)
        data = json.loads(out[out.index('{'):].splitlines()[0])
        res = []
        for t in data['trees']:
            res.extend(t['nodes'])
        return res

    def texts(self):
        return self.nodes('static_text')

    def bar(self):
        out = {}
        for n in self.texts():
            p = n['path']
            if p.endswith('status_line.status'):
                out['status'] = n['text']
            elif p.endswith('status_bar.hint'):
                out['hint'] = n['text']
            elif p.endswith('sketch_status'):
                out['readout'] = n['text']
        return out

    def status(self):
        return self.bar().get('status', '')

    def buttons(self):
        return self.nodes('button')

    def find_button(self, name, prefix=False, nth=0):
        hits = [n for n in self.buttons() if n.get('name') == name or (prefix and (n.get('name') or '').startswith(name))]
        if len(hits) <= nth:
            raise KeyError(name)
        return hits[nth]

    def press(self, name, prefix=False):
        assert name not in FORBIDDEN, name
        n = self.find_button(name, prefix)
        assert n.get('name') not in FORBIDDEN
        return self.rc('ui', 'act', f'node={n["id"]}', 'press', 'wait=1')

    def row_click(self, name, prefix=False, shift=False):
        rows = [n for n in self.buttons() if 'object_list' in n['path'] and (n.get('name') == name or (prefix and (n.get('name') or '').startswith(name)))]
        n = rows[0]
        x, y, w, h = n['bounds']
        cx, cy = int(x + min(w, 60) / 2), int(y + h / 2)
        extra = ['shift=1'] if shift else []
        self.rc('mouse', 'k=move', f'x={cx}', f'y={cy}', 'wait=1')
        return self.rc('mouse', 'k=click', f'x={cx}', f'y={cy}', *extra, 'wait=1')

    def resize(self, width, height=820):
        return self.rc('resize', f'w={width}', f'h={height}')

    def toggle_part(self, heading):
        ns = [n for n in self.nodes() if 'object_list' in n['path']]
        head = [n for n in ns if n.get('role') == 'button' and n.get('name') == heading][0]
        hy = head['bounds'][1] + head['bounds'][3] / 2
        box = min((n for n in ns if n.get('role') == 'check_box'), key=lambda n: abs(n['bounds'][1] + n['bounds'][3] / 2 - hy))
        x, y = int(box['bounds'][0] + box['bounds'][2] / 2), int(box['bounds'][1] + box['bounds'][3] / 2)
        self.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1')
        return self.rc('mouse', 'k=click', f'x={x}', f'y={y}', 'wait=1')

    def click(self, x, y, *extra):
        self.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1')
        return self.rc('mouse', 'k=click', f'x={x}', f'y={y}', *extra, 'wait=1')

    def key(self, c, *extra):
        return self.rc('key', 'c=' + c, *extra, 'wait=1')

    def fields(self):
        return self.nodes('text_field')

    def type_field(self, sel, value, enter=True):
        fs = self.fields()
        n = [f for f in fs if str(f['id']) == sel or f['path'].endswith(sel)][0]
        old = n.get('value') or n.get('text') or ''
        r = self.rc('ui', 'type', f'node={n["id"]}', 't=' + value, 'from=0', 'to=' + str(len(old.encode('utf8'))))
        back = [f for f in self.fields() if f['id'] == n['id']][0]
        got = back.get('value') or back.get('text')
        assert got == value, (got, value)
        if enter:
            self.key('ReturnKey')
        return got

    def quiet(self):
        last = [None]

        def ok():
            ns = self.nodes()
            t = json.dumps([(n['path'], n.get('name'), n.get('text'), n.get('value')) for n in ns if not n['path'].endswith('build_state') and 'object_list' not in n['path']])
            if BUSY.search(t) or any(n['path'].endswith('build_state') and 'checking' in (n.get('text') or '') for n in ns):
                last[0] = None
                return None
            if t == last[0]:
                return t
            last[0] = t
            return None
        return until(ok, 'a quiet window')

    def dump(self, show_all=True):
        lines = []
        for n in self.nodes():
            role = n.get('role')
            t = n.get('text') if n.get('text') not in (None, '') else n.get('value')
            if role in ('static_text', 'text_field') and t not in (None, ''):
                lines.append(f"{role[:4]} {n['path'].split('.')[-1]:24} {t}")
            elif role == 'button' and show_all and 'object_list' in n['path']:
                lines.append(f"row  {n.get('name')} {n.get('states')}")
        return lines


def scan(lines):
    return [l for l in lines if NUMBAD.search(l.split(' ', 2)[-1] if l else '')]


if __name__ == '__main__':
    w = W(sys.argv[1])
    cmd, args = sys.argv[2], sys.argv[3:]
    if cmd == 'dump':
        ls = w.dump()
        print('\n'.join(ls))
        bad = scan(ls)
        print('LAWN-SCAN:', bad if bad else 'none')
    elif cmd == 'scan':
        ls = w.dump()
        bad = scan(ls)
        print('LAWN-SCAN:', bad if bad else 'none')
    elif cmd == 'bar':
        print(json.dumps(w.bar(), ensure_ascii=False, indent=1))
    elif cmd == 'fields':
        for f in w.fields():
            print(f['id'], f['path'].split('.')[-1], repr(f.get('value') or f.get('text')), f['bounds'])
    elif cmd == 'buttons':
        for b in w.buttons():
            if not args or args[0].lower() in (b.get('name') or '').lower() or args[0] in b['path']:
                print(b['id'], repr(b.get('name')), b['path'][-60:], [round(v) for v in b['bounds']], b.get('states'))
    elif cmd == 'press':
        print(w.press(args[0], prefix=len(args) > 1)[:200]); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'row':
        w.row_click(args[0], prefix=False, shift=len(args) > 1); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'click':
        w.click(args[0], args[1], *args[2:]); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'key':
        w.key(args[0], *args[1:]); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'type':
        print('typed', repr(w.type_field(args[0], args[1], enter=(len(args) < 3 or args[2] != 'noenter')))); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'toggle':
        w.toggle_part(args[0]); w.quiet(); print(json.dumps(w.bar(), ensure_ascii=False))
    elif cmd == 'quiet':
        w.quiet(); print('quiet')
    elif cmd == 'raw':
        print(w.rc(*args))
