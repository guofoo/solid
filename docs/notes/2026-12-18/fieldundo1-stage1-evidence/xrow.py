"""Item 4 in real windows: a field never edited, and history carried across a visit or a row."""
from fu import *


def xrow(case):
    with window('x-' + case, FIX / 'two.solid') as w:
        w.row('Box 1')
        start = w.save('start')
        note = []
        if case == 'fresh-unedited':
            w.clickfield('pos_x'); w.undo(); note.append(w.read('pos_x'))
        elif case == 'typed-erased-then-row':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.text('1'); note.append(w.read('pos_x')); w.key('Backspace'); note.append(w.read('pos_x'))
            w.row('Box 2'); w.clickfield('pos_x'); note.append('box2=' + w.read('pos_x'))
            w.undo(); note.append(w.read('pos_x'))
        elif case == 'typed-erased-then-row-undoall':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.text('1'); w.key('Backspace'); note.append(w.read('pos_x'))
            w.row('Box 2'); w.clickfield('pos_x'); note.append('box2=' + w.read('pos_x'))
            for _ in range(4):
                w.undo(); note.append(w.read('pos_x'))
        elif case == 'written-then-row':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.key('Backspace'); w.key('ReturnKey'); w.quiet()
            w.row('Box 2'); w.clickfield('pos_x'); note.append('box2=' + w.read('pos_x'))
            w.undo(); note.append(w.read('pos_x'))
        elif case == 'typed-erased-away-back':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.text('1'); w.key('Backspace'); note.append(w.read('pos_x'))
            w.clickfield('name'); w.quiet(); w.clickfield('pos_x'); w.undo(); note.append(w.read('pos_x'))
        elif case == 'typed-erased-tab-back':
            w.clickfield('pos_x'); w.selall(); w.key('ArrowRight'); w.text('1'); w.key('Backspace'); note.append(w.read('pos_x'))
            w.key('Tab'); w.quiet(); w.key('Tab', 'shift=1'); w.undo(); note.append(w.read('pos_x'))
        w.quiet()
        shown = w.read('pos_x')
        w.key('ReturnKey'); w.quiet()
        st = w.status()
        b = w.save('final') if w.dirty() else w.doc.read_bytes()
        verdict = 'same-file' if b == start else 'CHANGED'
        out('\t'.join(['xrow', case, ' | '.join(map(repr, note)), repr(shown), repr(positions(start)), repr(positions(b)), verdict, st[:80]]))


if __name__ == '__main__':
    for c in sys.argv[1:]:
        try:
            xrow(c)
        except Exception:
            traceback.print_exc()
