"""Item 1: N-437's loss replayed: a question up (the close prompt, the save conflict), the field clicked
again, Backspace (or a typed digit undone), then the question's Save. Also the prompt dismissed and Return."""
from bv import *
import json, time


def posx(b):
    return json.loads(b)['items'][0]['position']


def btn(w, name, pathpart=''):
    hits = [b for b in w.buttons() if b.get('name') == name and pathpart in b['path'] and b['bounds'][2] > 0]
    assert hits, (name, pathpart, [b.get('name') for b in w.buttons() if 'object_list' not in b['path'] and b['bounds'][2] > 0])
    return hits[0]


def act(w, b):
    w.rc('ui', 'act', f'node={b["id"]}', 'press', 'wait=1')


def edit(w, how):
    w.clickfield('pos_x')
    w.selall()
    w.key('ArrowRight')
    if how == 'back':
        w.key('Backspace')
    elif how == 'undo':
        w.text('1')
        assert w.read('pos_x') == '12.3456791', w.read('pos_x')
        w.key('KeyZ', 'logo=1')
    got = w.read('pos_x')
    return got


def record(tag, got, b, extra=''):
    line = f'PROMPT\t{tag}\tfield={got}\tsaved_pos={posx(b)}\t{extra}'
    print(line, flush=True)
    with (HERE / 'replay2.tsv').open('a') as f:
        print(line, file=f)


def close_case(how, main=False):
    tag = 'close-' + how
    with window('replay2-' + tag, FIX / 'x12.solid', main=main) as w:
        w.row('Box 1')
        w.save('start')
        w.clickfield('pos_y'); w.replace('pos_y', '5'); w.key('ReturnKey'); w.quiet()
        w.clickfield('pos_x'); w.quiet()
        w.rc('close'); w.quiet()
        btn(w, 'Save', 'close_prompt')
        got = edit(w, how)
        w.snap('edited')
        act(w, btn(w, 'Save', 'close_prompt'))
        # the window closes after the Save; wait for the saved file
        r.until(lambda: posx(w.doc.read_bytes())[1] == 5, 'the prompt Save to reach the file')
        b = w.doc.read_bytes()
        (w.folder / 'after.solid').write_bytes(b)
        record(('main-' if main else '') + tag, got, b)


def dismissed_case(how, main=False):
    tag = 'dismissed-' + how
    with window('replay2-' + tag, FIX / 'x12.solid', main=main) as w:
        w.row('Box 1')
        w.save('start')
        w.clickfield('pos_y'); w.replace('pos_y', '5'); w.key('ReturnKey'); w.quiet()
        w.clickfield('pos_x'); w.quiet()
        w.rc('close'); w.quiet()
        got = edit(w, how)
        act(w, btn(w, 'Cancel', 'close_prompt')); w.quiet()
        after_cancel = w.read('pos_x')
        w.clickfield('pos_x'); w.key('ReturnKey'); w.quiet()
        st = w.status()
        b = w.save('after')
        record(('main-' if main else '') + tag, got, b, f'after_cancel={after_cancel} status={st!r}')


def conflict_case(how, main=False):
    tag = 'conflict-' + how
    with window('replay2-' + tag, FIX / 'x12.solid', main=main) as w:
        w.row('Box 1')
        w.save('start')
        w.clickfield('pos_y'); w.replace('pos_y', '5'); w.key('ReturnKey'); w.quiet()
        d = json.loads(w.doc.read_bytes())
        d['items'][0]['position'][2] = 1.0
        w.doc.write_text(json.dumps(d))
        w.clickfield('pos_x'); w.quiet()
        w.press('Save'); w.quiet()
        print('QUESTION', w.status(), [b.get('name') for b in w.buttons() if 'object_list' not in b['path'] and b['bounds'][2] > 0][:30], flush=True)
        w.snap('question')
        got = edit(w, how)
        w.snap('edited')
        act(w, btn(w, 'Overwrite', 'save_conflict'))
        r.until(lambda: posx(w.doc.read_bytes())[1] == 5, 'Overwrite to reach the file')
        w.quiet()
        b = w.doc.read_bytes()
        (w.folder / 'after.solid').write_bytes(b)
        record(('main-' if main else '') + tag, got, b, w.status()[:80])


if __name__ == '__main__':
    main = 'main' in sys.argv
    cases = []
    for name in sys.argv[1:]:
        if name == 'main':
            continue
        kind, how = name.split('-')
        cases.append(({'close': close_case, 'dismissed': dismissed_case, 'conflict': conflict_case}[kind], (how, main)))
    batch(cases)
