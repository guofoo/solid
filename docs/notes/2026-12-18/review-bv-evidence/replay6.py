"""Item 3: Cmd-S as the exit (the key, not the button), and the close prompt's Save with the same text typed."""
from bv import *
from replay1 import setup, value_of
import json


def out(line):
    print(line, flush=True)
    with (HERE / 'replay6.tsv').open('a') as f:
        print(line, file=f)


def cmds(which, mode):
    src = {'angle': FIX / 'angle.solid', 'posx': FIX / 'x12.solid'}[which]
    with window(f'replay6-cmds-{which}-{mode}', src) as w:
        key = setup(w, which)
        a = w.save('start')
        shown = w.read(key)
        w.clickfield(key)
        if mode == 'leftBack':
            w.selall(); w.key('ArrowLeft'); w.key('Backspace')
        elif mode == 'rightDel':
            w.selall(); w.key('ArrowRight'); w.key('Delete')
        elif mode == 'remoteEmpty':
            w.rc('ui', 'type', 'node=' + str(w.field(key)['id']), 't=', 'from=0', 'to=0')
        elif mode == 'realBack':
            w.selall(); w.key('ArrowRight'); w.key('Backspace')
        elif mode == 'sameTyped':
            w.replace(key, shown)
        held = w.read(key)
        w.quiet(); dirty = w.dirty(); m0 = os.stat(w.doc).st_mtime_ns
        w.key('KeyS', 'logo=1')
        r.until(lambda: os.stat(w.doc).st_mtime_ns != m0 and re.search('Saved |Cannot save', w.status()) and not w.dirty(), 'Cmd-S save')
        w.quiet()
        b = w.doc.read_bytes()
        (w.folder / 'after.solid').write_bytes(b)
        out(f'CMDS\t{which}\t{mode}\tshown={shown}\theld={held}\tfile={value_of(which, b) if which == "angle" else json.loads(b)["items"][0]["position"][0]!r}\tsame={a == b}\tdirty_before_cmds={dirty}\t{w.status()[:60]!r}')


def prompt_same():
    with window('replay6-prompt-same', FIX / 'x12.solid') as w:
        w.row('Box 1')
        w.save('start')
        w.clickfield('pos_y'); w.replace('pos_y', '5'); w.key('ReturnKey'); w.quiet()
        w.clickfield('pos_x'); w.quiet()
        w.rc('close'); w.quiet()
        w.clickfield('pos_x'); w.replace('pos_x', '12.345679')
        b0 = [b for b in w.buttons() if b.get('name') == 'Save' and 'close_prompt' in b['path']][0]
        w.rc('ui', 'act', f'node={b0["id"]}', 'press', 'wait=1')
        r.until(lambda: json.loads(w.doc.read_bytes())['items'][0]['position'][1] == 5, 'prompt save')
        b = w.doc.read_bytes()
        (w.folder / 'after.solid').write_bytes(b)
        out(f'PROMPTSAME\tfile={json.loads(b)["items"][0]["position"]}')


if __name__ == '__main__':
    batch([(cmds, (k, m)) for k in ('angle', 'posx') for m in ('leftBack', 'rightDel', 'remoteEmpty', 'realBack', 'sameTyped')] + [(prompt_same, ())])
