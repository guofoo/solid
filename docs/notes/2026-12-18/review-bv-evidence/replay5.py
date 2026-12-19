"""Item 3, law N (d): names with combining marks and emoji around the cut, five widths."""
from bv import *
import json

BASE = 'Front axle mounting plate on the right hand side of the bracket supporting the upper bearings and the cover of the main housing under the outer'
NAMES = {
    # 14 leading characters kept: put a combining acute as the 15th character, and one as the 6th from the end
    'combining': 'Résumé plateé' + '́' + BASE[:100] + 'café é',
    'emoji': 'Plate \U0001F468‍\U0001F469‍\U0001F467 rig' + BASE[:110] + '\U0001F44D\U0001F3FD end\U0001F600',
    'wide': 'W' * 150,
}


def out(line):
    print(line, flush=True)
    with (HERE / 'replay5.tsv').open('a') as f:
        print(line, file=f)


def pattern(tag, name, angle='359.9999996'):
    d = json.loads(BOX.read_bytes())
    d['items'][0]['position'] = [100, 0, 0]
    d['items'][0]['name'] = name
    src = FIX / f'n-{tag}.solid'
    src.write_text(json.dumps(d, ensure_ascii=False))
    with window(f'replay5-{tag}', src) as w:
        w.press('Circular Pattern'); w.row(name)
        w.type_field('feature_pick_value', angle); w.quiet()
        w.type_field('feature_pick_count', '3'); w.quiet()
        w.press('Y axis')
        r.until(lambda: '48000 mm3' in str(w.nodes()), 'volume after pattern')
        for width in (1320, 760, 600, 517, 483):
            w.resize(width); w.quiet()
            s = w.status()
            ok = '360 degrees (stops short)' in s
            out(f'NAMES\t{tag}\twidth={width}\tword_kept={ok}\t{s!r}')
        w.frame('483')
        b = w.save('made')
        out(f'NAMES\t{tag}\tfile_angle={json.loads(b)["items"][-1]["pattern"]["angle"]}\tsource_name_intact={json.loads(b)["items"][0]["name"] == name}')


if __name__ == '__main__':
    batch([(pattern, (t, n)) for t, n in NAMES.items()])
