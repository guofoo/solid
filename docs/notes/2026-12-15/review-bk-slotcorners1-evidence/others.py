import sys, json; sys.path.insert(0, '.')
from d import *
from replay import size_put, SQ
from side import pts, fmt
def px(u, v): return round(650+3.29*u), round(450-3.29*v)
def drag(a, b):
    x0, y0 = px(*a); x1, y1 = px(*b)
    remote('mouse', 'k=move', f'x={x0}', f'y={y0}', 'wait=1')
    remote('mouse', 'k=down', f'x={x0}', f'y={y0}', 'wait=1')
    for i in range(1, 5):
        remote('mouse', 'k=move', f'x={round(x0+(x1-x0)*i/4)}', f'y={round(y0+(y1-y0)*i/4)}', 'wait=1')
    remote('mouse', 'k=up', f'x={x1}', f'y={y1}', 'wait=1'); settle()
def labels():
    out = []
    for l in ui().splitlines():
        m = re.search(r'static_text "([^"]*)" (\d+),', l)
        if m and int(m[2]) > 1070: out.append(m[1][:40])
    return out
def typed(label, value):
    n = field(label); put(n, value); print(f'   {label} {value}: {status()!r}', flush=True)
def run(which):
    out = {}
    with window('rectrow', which):
        draw('Rectangle', (10,10),(50,30)); pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,10)); print('  ', labels())
        typed('Width', '60'); save('w')
        pick((30,10)); typed('Height', '30'); save('h')
        out['rectrow'] = [(W.dir/f'{n}.solid').read_bytes() for n in ('w', 'h')]
    with window('circlerow', which):
        draw('Circle', (30,20),(40,20)); pick((40,20)); size_put('2, 35, X'); press('Sketch Row'); settle()
        pick((75,20)); print('  ', labels()); typed('Diameter', '30'); save('d')
        out['circlerow'] = [(W.dir/'d.solid').read_bytes()]
    with window('point', which):
        draw('Point', (30,20)); pick((30,20)); print('  ', labels())
        typed('U', '40'); typed('V', '30'); save('p')
        out['point'] = [(W.dir/'p.solid').read_bytes()]
    with window('drag', which):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return'); pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        press('Pick'); drag((50,30), (58,30)); print('   drag', status()); d = save('drag'); print('  ', pts(d))
        out['drag'] = [(W.dir/'drag.solid').read_bytes()]
    with window('filletdrag', which):
        draw('Rectangle', (10,10),(50,30)); pick((50,30)); size_put('5'); press('Sketch Fillet'); settle()
        press('Pick'); drag((10,10), (18,10)); print('   drag', status()); d = save('drag'); print('  ', pts(d))
        out['filletdrag'] = [(W.dir/'drag.solid').read_bytes()]
    with window('rowapply', which):
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return'); pick(*SQ); size_put('2, 45, Y'); press('Sketch Row'); settle()
        pick((30,55)); n = field('Count'); put(n, '3', enter=False); press('Apply Row'); settle(); print('   apply', status())
        d = save('apply'); print('   outlines', len(sk(d)['outlines']), pts(d))
        out['rowapply'] = [(W.dir/'apply.solid').read_bytes()]
    return out
a = run('before'); b = run('trial')
for k in a:
    print(k, 'byte for byte before == trial:', a[k] == b[k], flush=True)
