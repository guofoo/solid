"""Item 1: BT's second read's two findings replayed: three empty operations x four exits on four values.
Then a positive control per value: the whole text selected and the same text typed over it (law (2): writes)."""
from bv import *
import json


def many():
    n = 64
    num = 2.123456789
    s = dict(plane='xy', points=[], curves=[], constraints=[], outlines=[], next_ids=[n + 1] * 3)
    for i in range(1, n + 1):
        d = num if i == 1 else 2
        s['points'].append(dict(id=i, at=[i * 5, 0]))
        s['curves'].append(dict(id=i, number=i, type='circle', center=i, radius=d / 2))
        s['constraints'].append(dict(id=i, number=i, type='diameter', curve=i, value=d))
        s['outlines'].append(dict(id=i, curves=[i]))
    p = FIX / 'many.solid'
    p.write_text(json.dumps(dict(format='solid-document', version=31, units='mm', next_id=2, items=[dict(id=1, name='Sketch 1', position=[0] * 3, rotation=[0] * 3, color=[138, 160, 186], visible=True, sketch=s)])))
    return p


def value_of(which, data):
    d = json.loads(data)
    if which == 'angle':
        return d['items'][1]['pattern']['angle']
    if which == 'posx':
        return d['items'][0]['position'][0]
    cons = d['items'][0]['sketch']['constraints']
    if which == 'length':
        return next(c['value'] for c in cons if c['type'] == 'length')
    return cons[0]['value']


def setup(w, which):
    if which == 'angle':
        w.row('Circular Pattern 1')
        r.until(lambda: '48000 mm3' in str(w.nodes()), '48000 partial sweep')
        return 'param4'
    if which == 'posx':
        w.row('Box 1')
        return 'pos_x'
    w.row('Sketch 1')
    w.press('Edit Sketch')
    w.quiet()
    w.press('Length 1 =' if which == 'length' else 'Diameter 1 =', True)
    w.quiet()
    return 'param0'


OTHER = {'param4': 'param5', 'pos_x': 'pos_y', 'param0': 'name'}


def other_field(w, key):
    return OTHER[key]
    for f in w.fields():
        k = f['path'].split('.')[-1]
        if k not in (key, 'name') and f['bounds'][2] > 0:
            return k
    raise KeyError('no other field')


def door_case(w, which, key, mode, leave, start_bytes, shown):
    w.clickfield(key)
    if mode == 'leftBack':
        w.selall(); w.key('ArrowLeft'); w.key('Backspace')
    elif mode == 'rightDel':
        w.selall(); w.key('ArrowRight'); w.key('Delete')
    elif mode == 'remoteEmpty':
        out = w.rc('ui', 'type', 'node=' + str(w.field(key)['id']), 't=', 'from=0', 'to=0')
    elif mode == 'sameTyped':
        w.replace(key, shown)
    elif mode == 'sameRemote':
        w.type_field(key, shown, enter=False)
    got = w.read(key)
    assert got == shown, (mode, got, shown)
    if leave == 'click':
        w.clickfield(other_field(w, key))
    elif leave != 'Save':
        w.key(leave)
    w.quiet()
    status = w.status()
    b = w.save(f'{mode}-{leave}')
    status += f' dirty_before_save={w.was_dirty}'
    vol = [n.get('text') for n in w.texts() if n['path'].endswith('measure')]
    line = f'DOOR\t{which}\t{mode}\t{leave}\tshown={got}\tvalue={value_of(which, b)!r}\tsame_bytes={b == start_bytes}\t{status[:90]!r}\t{vol}'
    print(line, flush=True)
    with (HERE / 'replay1.tsv').open('a') as f:
        print(line, file=f)
    return b


def run(which, main=False):
    src = {'angle': FIX / 'angle.solid', 'posx': FIX / 'posx.solid', 'length': FIX / 'length.solid', 'diameter': many()}[which]
    with window('replay1-' + which, src, main=main) as w:
        key = setup(w, which)
        start = w.save('start')
        shown = w.read(key)
        w.snap('start')
        for mode in ['leftBack', 'rightDel', 'remoteEmpty']:
            for leave in ['ReturnKey', 'Tab', 'click', 'Save']:
                if which != 'posx' and which != 'angle':
                    # dimension panel: re-press the label in case the panel moved on
                    if key not in [f['path'].split('.')[-1] for f in w.fields()]:
                        w.press('Length 1 =' if which == 'length' else 'Diameter 1 =', True); w.quiet()
                b = door_case(w, which, key, mode, leave, start, shown)
        # positive controls: law (2), same characters put in
        door_case(w, which, key, 'sameTyped', 'ReturnKey', start, shown)
        w.snap('control')
        if which == 'posx':
            # a real edit through each exit writes (the exits are live)
            for j, leave in enumerate(['ReturnKey', 'Tab', 'click', 'Save']):
                if key not in [f['path'].split('.')[-1] for f in w.fields()]:
                    w.row('Box 1')
                w.clickfield(key); w.replace(key, str(j + 5))
                if leave == 'click': w.clickfield(other_field(w, key))
                elif leave != 'Save': w.key(leave)
                w.quiet(); b = w.save('real-' + leave)
                line = f'REAL\t{leave}\ttyped={j+5}\tvalue={value_of(which, b)!r}'
                print(line, flush=True)
                with (HERE / 'replay1.tsv').open('a') as f: print(line, file=f)


if __name__ == '__main__':
    batch([(run, (k,)) for k in sys.argv[1:]])
