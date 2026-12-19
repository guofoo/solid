"""Item 1: BT's first read's four findings, and the second read's 150-character source at 483 points."""
from bv import *
from replay1 import setup, value_of
import json

E = Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/finishsay1-stage1-evidence/parts')
SOURCE = 'Front axle mounting plate on the right hand side of the bracket supporting the upper bearings and the cover of the main housing under the outer casing'
LONG = 'The housing that holds the long bearing on the left side of the assembly with the lubricator and the motor mounting plate'


def out(line):
    print(line, flush=True)
    with (HERE / 'replay3.tsv').open('a') as f:
        print(line, file=f)


def via11(which):
    src = {'posx': FIX / 'posx.solid', 'length': FIX / 'length.solid'}[which]
    with window('replay3-via11-' + which, src) as w:
        key = setup(w, which)
        a = w.save('start')
        shown = w.read(key)
        w.clickfield(key); w.replace(key, '11'); w.replace(key, shown)
        w.key('ReturnKey'); w.quiet()
        st = w.status()
        b = w.save('after')
        out(f'VIA11\t{which}\tshown={shown}\tbefore={value_of(which, a)!r}\tafter={value_of(which, b)!r}\t{st[:100]!r}')


def opened(w):
    return any(n.get('name') == 'Finish Sketch' for n in w.buttons())


def mid(w, x=0, y=0):
    a, b, c, d = w.nodes('canvas')[0]['bounds']
    w.click(round(a + c / 2 + x), round(b + d / 2 + y))
    w.quiet()


def pattern(angle, width, name):
    d = json.loads(BOX.read_bytes())
    d['items'][0]['position'] = [100, 0, 0]
    d['items'][0]['name'] = name
    src = FIX / f'src{len(name)}.solid'
    src.write_text(json.dumps(d))
    with window(f'replay3-pattern{len(name)}-{angle}-{width}', src) as w:
        w.press('Circular Pattern'); w.row(name)
        w.type_field('feature_pick_value', angle); w.quiet()
        w.type_field('feature_pick_count', '3'); w.quiet()
        w.press('Y axis')
        vol = '48000 mm3' if angle != '360' else '72000 mm3'
        r.until(lambda: vol in str(w.nodes()), 'volume after pattern')
        full = w.status()
        w.resize(width); w.quiet()
        s = w.status()
        w.snap('fitted'); w.frame('fitted')
        b = w.save('made')
        out(f'PATTERN\tname{len(name)}\t{angle}\twidth={width}\tfitted={s!r}\tfull={full!r}\tfile_angle={json.loads(b)["items"][-1]["pattern"]["angle"]}')


def failed(first, width=760):
    with window(f'replay3-failed{first}', E / 'badbody.solid.unchecked', width) as w:
        w.row('Extrude 1')
        r.until(lambda: 'overlap' in str(w.nodes()), 'settled failure')
        w.key('Escape'); w.quiet()
        if first:
            w.press('Sketch on Face')
        w.row('Extrude 1')
        if not first:
            w.press('Sketch on Face')
        w.quiet()
        s = w.status()
        w.snap('obstacle')
        w.resize(1320); w.quiet(); w.front()
        for x in [650, 480, 810, 550, 750, 400]:
            w.click(x, 450); w.quiet()
            if opened(w):
                break
        out(f'FAILED\ttool_first={first}\t{s!r}\topened={opened(w)}')


def hidden_long(width, first):
    with window(f'replay3-long{width}{first}', BOX, width) as w:
        w.row('Part 1')
        w.type_field('name', LONG); w.quiet(); w.key('Escape'); w.quiet()
        w.toggle_part(LONG); w.quiet()
        if first:
            w.press('Sketch on Face')
        w.row('Box 1')
        if not first:
            w.press('Sketch on Face')
        w.quiet()
        s = w.status()
        w.snap('words'); w.frame('words')
        w.toggle_part(LONG); w.quiet()
        w.resize(1320); w.quiet()
        w.press('Sketch on Face'); w.front(); mid(w)
        out(f'LONG\twidth={width}\ttool_first={first}\t{s!r}\topened={opened(w)}')


if __name__ == '__main__':
    which = sys.argv[1]
    if which == 'via11':
        batch([(via11, (k,)) for k in ('posx', 'length')])
    elif which == 'pattern':
        batch([(pattern, (a, 483, SOURCE)) for a in ('359.9999996', '360')] + [(pattern, (a, 517, SOURCE + ' of the truck')) for a in ('359.9999996', '360')])
    elif which == 'failed':
        batch([(failed, (f,)) for f in (False, True)])
    elif which == 'long':
        batch([(hidden_long, (wd, f)) for wd in (483, 760) for f in (True, False)])
