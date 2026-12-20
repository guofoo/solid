"""fieldundo1 round 5 windows: a field of a Sketch Row the refused visit did not visit.
Spacing 10 typed over with 14 and given back 10 (its own visit), then Count 1 and a real click
on Apply Row (refused); back in Spacing by a click, Cmd+Z. Hidden private windows (fu.window),
each ended with the remote client's quit.
Usage: [REVIEW_APP_DIR=<dir of solid>] python3 r5w.py <label>"""
import sys
LABEL = sys.argv[1]
sys.argv = sys.argv[:1]
from fu import *
OUT = HERE / f'r5-windows-{LABEL}.tsv'


def out(*cells):
    line = '\t'.join([LABEL] + [str(c) for c in cells])
    print(line, flush=True)
    with OUT.open('a') as f:
        print(line, file=f)


def focus(w, k):
    return 'focused' in w.field(k)['states']


def unvisited(other, first, back_to, field, refused):
    with window(f'r5-{LABEL}-{other}', FIX / 'length.solid') as w:
        w.row('Sketch 1'); w.press('Edit Sketch'); w.quiet(); w.press('Circle'); w.quiet()
        w.click(970, 397); w.click(1010, 397); w.quiet(); w.key('Escape'); w.quiet(); w.click(1010, 397); w.quiet()
        w.press('Sketch Row'); w.quiet()
        w.clickfield(other); assert focus(w, other)
        shown = w.read(other)
        w.replace(other, first); w.replace(other, back_to)
        w.clickfield(field); assert focus(w, field)
        w.replace(field, refused)

        def apply():
            x, y, a, b = w.find_button('Apply Row')['bounds']; w.click(int(x + a / 2), int(y + b / 2)); w.quiet()
        apply()
        said = w.status()
        w.clickfield(other); assert focus(w, other)
        before = w.read(other)
        w.undo(); z = w.read(other)
        out('Sketch Row ' + other, f'{other} {shown}: typed {first}, given back {back_to}; {field} {refused}, a click on Apply Row',
            said[:70], f'{other} reads {before!r}', f'Cmd+Z back in {other} shows {z!r}')


for args in [('copy_spacing', '14', '10', 'copy_count', '1'), ('copy_count', '5', '2', 'copy_spacing', 'oops')]:
    try:
        unvisited(*args)
    except Exception:
        traceback.print_exc()
