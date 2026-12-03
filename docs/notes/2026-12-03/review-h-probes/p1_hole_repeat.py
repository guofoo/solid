import sys; sys.path.insert(0, '.')
from win import *
fx = sys.argv[1]; tool = sys.argv[2]
p = copy(SCR / f'fx/{fx}.solid', f'p1-{fx}-{tool.replace(" ", "")}.solid')
with opened(p) as w:
    hole = sys.argv[3] if len(sys.argv) > 3 else 'Hole 1'; w.press(hole); w.expect('text_field ="Hole 1"')
    w.press(tool)
    time.sleep(0)
    if tool == 'Mirror':
        t = w.ui()
        print([l for l in t.splitlines() if 'menu' in l or 'Choose' in l or 'Front' in l][:20])
        print('STATUS', re.findall(r'static_text "([^"]*)" 11,869', t))
    row = {'Linear Pattern': 'Linear Pattern 1', 'Circular Pattern': 'Circular Pattern 1', 'Mirror': 'Mirror 1'}[tool]
    try:
        w.expect(f'button "{row}')
    except AssertionError as e:
        print('NO ROW', str(e)[-1500:])
    w.idle()
    t = w.ui()
    print('STATUS', re.findall(r'static_text "([^"]*)" 11,869', t))
    print('ROWS', re.findall(r'button "([^"]*)" focusable (?:54|70|86|102),', t))
    w.press('Chamfer 1'); w.expect('text_field ="Chamfer 1"'); w.idle()
    t = w.ui()
    print('VOL', re.findall(r'volume [^"]*', t), re.findall(r'Mass [^"]*', t), re.findall(r'area [^"]*', t))
    doc = w.save()
    for it in doc['items']:
        k = [x for x in it if x not in ('id','name','position','rotation','color','visible','density')]
        print(it['id'], it['name'], {x: it[x] for x in k})
