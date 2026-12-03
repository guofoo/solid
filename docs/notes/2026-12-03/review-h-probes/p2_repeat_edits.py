import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'out/p1-hole-fillet-chamfer-LinearPattern.solid', 'p2-edits.solid')
def st(t): return re.findall(r'static_text "([^"]*)" 11,869', t)
def rows(t): return re.findall(r'button "([^"]*)" focusable (?:54|70|86|102),', t)
def vol(w, row='Chamfer 1'):
    w.press(row); w.expect(f'text_field ="{row}"'); w.idle(); t = w.ui()
    return re.findall(r'volume [^"]*', t), re.findall(r'Mass [^"]*', t)
with opened(p) as w:
    w.idle(); print('open', rows(w.ui()), vol(w))
    # pattern of that pattern
    w.press('Linear Pattern 1'); w.expect('text_field ="Linear Pattern 1"')
    w.press('Linear Pattern'); w.expect('button "Linear Pattern 2'); w.idle(); t = w.ui()
    print('pattern of pattern:', st(t), rows(t), vol(w))
    w.press('Undo'); w.idle(); t = w.ui(); print('undo:', st(t), rows(t), vol(w))
    w.press('Redo'); w.idle(); t = w.ui(); print('redo:', st(t), rows(t), vol(w))
    w.press('Undo'); w.idle()
    # suppress the Hole
    w.press('Hole 1'); w.expect('text_field ="Hole 1"')
    w.press('Suppressed', 'check_box', 'toggle'); w.idle(); t = w.ui(); print('suppress hole:', st(t), rows(t), vol(w))
    w.press('Undo'); w.idle(); print('undo:', rows(w.ui()), vol(w))
    # delete the Fillet
    w.press('Fillet 1'); w.expect('text_field ="Fillet 1"'); w.press('Delete'); w.idle(); t = w.ui()
    print('delete fillet:', st(t), rows(t), vol(w, rows(t)[-1]))
    w.press('Undo'); w.idle(); print('undo:', rows(w.ui()), vol(w))
    # roll back to before the Fillet and forward
    w.press('Fillet 1'); w.expect('text_field ="Fillet 1"'); w.press('Roll Back'); w.idle(); t = w.ui()
    print('roll back:', st(t), rows(t), re.findall(r'volume [^"]*', t))
    print([l for l in t.splitlines() if 'Roll' in l])
    w.frame('p2-rolled')
    for name in ('Roll Forward', 'Roll to End', 'Roll Back'):
        if f'button "{name}"' in t and name != 'Roll Back':
            w.press(name); break
    w.idle(); t = w.ui(); print('forward:', st(t), rows(t), vol(w))
    d = w.save()
    print([ (i['id'], i['name']) for i in d['items']])
    print('pattern source', [i for i in d['items'] if i['name'] == 'Linear Pattern 1'][0]['pattern']['source'])
with opened(p, 'p2-reopen') as w:
    w.idle(); print('reopen', rows(w.ui()), vol(w))
