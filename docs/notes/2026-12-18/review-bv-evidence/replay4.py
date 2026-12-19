"""Item 3: one step to the side."""
from bv import *
from replay1 import door_case, setup, value_of, many
import json


def out(line):
    print(line, flush=True)
    with (HERE / 'replay4.tsv').open('a') as f:
        print(line, file=f)


def two_boxes():
    d = json.loads(BOX.read_bytes())
    d['next_id'] = 3
    d['items'][0]['position'] = [2.123456789, 3.987654321, 0]
    d['items'].append(dict(d['items'][0], id=2, name='Box 2', visible=True, position=[2.123456711, 93.987654321, 0]))
    p = FIX / 'two.solid'
    p.write_text(json.dumps(d))
    return p


def positions(b):
    return [(i['name'], i['position'][:2]) for i in json.loads(b)['items']]


def vol(w):
    return [n.get('text') for n in w.texts() if n['path'].endswith('measure')]


def undo_across(variant, main=False):
    with window(f'replay4-undo-{variant}', FIX / 'angle.solid', main=main) as w:
        key = setup(w, 'angle')
        a = w.save('start')
        w.clickfield(key); w.replace(key, '11'); w.key('ReturnKey'); w.quiet()
        s1 = w.status(); v1 = vol(w)
        if variant == 'reclick':
            w.clickfield(key)
        w.key('KeyZ', 'logo=1'); w.quiet()
        held = w.read(key); s2 = w.status()
        w.snap('undone')
        if variant != 'save':
            w.key('ReturnKey'); w.quiet()
        s3 = w.status()
        b = w.save('after')
        out(f'UNDO\t{"main" if main else "branch"}\t{variant}\tafter11={s1!r} {v1}\tfield_after_undo={held!r}\tbar_after_undo={s2[:70]!r}\texit={s3[:70]!r}\tfile={value_of("angle", b)!r}\t{vol(w)}')


def rows(case, main=False):
    with window(f'replay4-rows-{case}', two_boxes(), main=main) as w:
        w.row('Box 1')
        a = w.save('start')
        note = ''
        if case == 'back-then-row':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.text('1'); w.key('Backspace')
            note = w.read('pos_x')
            w.row('Box 2'); w.clickfield('pos_x'); note += ' box2=' + w.read('pos_x'); w.key('ReturnKey'); w.quiet()
        elif case == 'edit-then-row':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.key('Backspace')
            note = w.read('pos_x')
            w.row('Box 2'); w.clickfield('pos_x'); note += ' box2=' + w.read('pos_x'); w.key('ReturnKey'); w.quiet()
        elif case == 'tab-and-back':
            w.clickfield('pos_x'); w.key('Tab'); w.key('Tab', 'shift=1'); note = w.read('pos_x'); w.key('ReturnKey'); w.quiet()
        elif case == 'two-fields':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.key('Backspace'); note = w.read('pos_x'); w.key('Tab'); w.quiet()
            w.clickfield('pos_y'); w.selall(); w.key('ArrowRight'); w.text('1'); w.key('Backspace'); note += ' y=' + w.read('pos_y'); w.key('Tab'); w.quiet()
        elif case == 'edit-tab-back-undo':
            # edited, Tab writes; Shift-Tab back; the field's Undo; Return
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.key('Backspace'); w.key('Tab'); w.quiet()
            w.key('Tab', 'shift=1'); w.key('KeyZ', 'logo=1'); note = w.read('pos_x'); w.key('ReturnKey'); w.quiet()
        st = w.status()
        b = w.save('after')
        out(f'ROWS\t{"main" if main else "branch"}\t{case}\tfields={note}\tstatus={st[:60]!r}\tfile={positions(b)}\tsame={a == b}')


def queued(case):
    with window(f'replay4-queued-{case}', many()) as w:
        key = setup(w, 'diameter')
        a = w.save('start')
        w.clickfield(key); w.selall(); w.key('ArrowRight'); w.key('Backspace')
        first = w.read(key)
        w.key('ReturnKey')
        seen = w.status()
        w.clickfield(key)
        if case == 'second-backspace':
            w.selall(); w.key('ArrowRight'); w.key('Backspace')
        elif case == 'empty-op':
            w.selall(); w.key('ArrowLeft'); w.key('Backspace')
        elif case == 'typed-undone':
            w.selall(); w.key('ArrowRight'); w.text('7'); w.key('KeyZ', 'logo=1')
        mid = w.read(key)
        w.press('Save')
        r.until(lambda: re.search('Saved |Cannot save', w.status()), 'save')
        w.quiet()
        b = w.doc.read_bytes()
        (w.folder / 'after.solid').write_bytes(b)
        out(f'QUEUED\t{case}\tfirst={first}\tbar_after_return={seen[:60]!r}\tfield_before_save={mid}\tfinal_field={w.read(key)}\tfile={value_of("diameter", b)!r}\tstatus={w.status()[:80]!r}')


def same_remote(which):
    src = {'angle': FIX / 'angle.solid', 'posx': FIX / 'posx.solid'}[which]
    with window(f'replay4-sameremote-{which}', src) as w:
        key = setup(w, which)
        a = w.save('start')
        shown = w.read(key)
        b = door_case(w, which, key, 'sameRemote', 'ReturnKey', a, shown)
        out(f'SAMEREMOTE\t{which}\tshown={shown}\tfile={value_of(which, b)!r}\tsame={a == b}')


if __name__ == '__main__':
    what = sys.argv[1]
    main = 'main' in sys.argv[2:]
    if what == 'undo':
        batch([(undo_across, (v, m)) for v in ('stay', 'reclick', 'save') for m in (False, True)])
    elif what == 'rows':
        batch([(rows, (c, main)) for c in ('back-then-row', 'edit-then-row', 'tab-and-back', 'two-fields', 'edit-tab-back-undo')])
    elif what == 'queued':
        batch([(queued, (c,)) for c in ('second-backspace', 'empty-op', 'typed-undone')])
    elif what == 'same':
        batch([(same_remote, (k,)) for k in ('angle', 'posx')])
