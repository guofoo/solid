import sys; sys.path.insert(0, '.')
from win import *
src = Path(sys.argv[1]); p = copy(src, 'p9-' + src.name)
with opened(p) as w:
    w.idle(); t = w.ui()
    names = [n for n in rows(t)]
    for n in names:
        w.press(n); w.idle(); t = w.ui()
        v = re.findall(r'static_text "([^"]*volume[^"]*)"', t); m = re.findall(r'static_text "(Mass[^"]*)"', t); a = re.findall(r'static_text "(area[^"]*|about [0-9.]+ mm2[^"]*)"', t)
        flags = ['about' in ' '.join(x) for x in (v, m, a)]
        mark = '' if len(set(flags)) == 1 else '   <-- MIXED'
        print(f'{n}: vol={v} mass={m} area={a}{mark}', flush=True)
