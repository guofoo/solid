import json
def rowlist(): return re.findall(r'button "([^"]*\([^"]*\))" focusable', w.ui())
def rowname(n): return next((r for r in rowlist() if r.split(' (')[0] == n), n)
def texts(): return re.findall(r'static_text "([^"]*)"', w.ui())
def st(): return [m.group(1) for m in re.finditer(r'static_text "([^"]*)" (\d+),(\d+)', w.ui()) if int(m.group(3)) >= 860 and not m.group(1).startswith('Drag')][:1]
def stored(tag):
    w.press('Save'); w.expect('Saved')
    d = json.load(open(run / 'part.solid')); f = [i for i in d['items'] if i['name'] == 'Fillet 1'][0]
    print(f'K {tag} saved:', json.dumps({k: v for k, v in f.items() if k in ('kind',)})[:200], json.dumps([{k: v for k, v in p.items() if k in ("description", "ends")} for p in f['pick_names']])[:400])
w.press(rowname('Fillet 1'))
ui = w.ui(); print('K fields:', re.findall(r'#([0-9a-f]+) text_field ="([^"]*)"', ui)[:6])
node = re.search(r'#([0-9a-f]+) text_field ="2"', ui)
w.rc('ui', 'type', f'node={node[1]}', 't=30', 'from=0', 'to=1'); w.key('ReturnKey'); w.settle('radius'); w.settle('exact')
print('K after radius 30:', st(), rowlist())
w.press(rowname('Fillet 1')); w.press('Edges'); w.settle('edges'); print('K Edges:', st(), [s for s in texts() if re.match(r'^\d+ edges?', s)])
w.key('ReturnKey'); w.settle('return'); w.settle('exact'); print('K after Return:', st(), rowlist())
stored('after Return')
w.press('Undo'); w.settle('undo'); print('K Undo:', st(), rowlist()); stored('after Undo')
