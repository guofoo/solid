"""Law H by hand: from a state, read the bar's closing whole, do exactly what it says (the check box
of each part it names, Escape for 'leave the tool', the row it names, Properties where it says),
and see that every notice the bar left out was on the window by the end. The notices are taken
from the window itself in a wide state with every part shown (each marked row selected)."""
import subprocess as sp, os, shutil, sys, json, re
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import r, replayF as F

PARTS = F.EVID / 'parts'
PIECES = {  # the notices' leading words, hand-written from the fixtures' bars
    'pattern': 'lands off the part',
    'union': 'The bodies do not touch',
}


def tree_rows(w):
    return [n for n in w.buttons() if 'object_list' in n['path'] and n['path'].endswith('.1.name')]


def marked_rows(w):
    ns = [n for n in w.nodes() if 'object_list' in n['path']]
    marks = [n for n in ns if n['path'].endswith('notice_mark')]
    rows = [n for n in ns if n.get('role') == 'button' and n['path'].endswith('.1.name')]
    out = []
    for m in marks:
        my = m['bounds'][1] + m['bounds'][3] / 2
        best = min(rows, key=lambda n: abs(n['bounds'][1] + n['bounds'][3] / 2 - my))
        out.append(best.get('name'))
    # rows whose caption carries a count also hold a notice
    out += [n.get('name') for n in rows if '(' in (n.get('name') or '') and n.get('name') not in out]
    return out


def props(w):
    return ' '.join(n.get('text') or '' for n in w.texts() if 'selection_note' in n['path'])


def follow(w, log, limit=8):
    """Do what the closing says, step by step. Returns the texts read on the way."""
    read = []
    for step in range(limit):
        bar = w.status()
        read.append(bar)
        read.append(props(w))
        log.append(f'    bar: {bar}')
        acts = []
        if all(v in ' '.join(read) for v in PIECES.values()) and 'show ' not in bar.lower():
            break
        m = re.search(r'(?:There is more: |Read the notice in Properties\. )(leave the tool, )?[Ss]how (.+?), then select (.+?) in the tree$', bar)
        m2 = re.search(r'Show (.+?) to select its rows\. (?:Then select (.+?) in the tree to read the notice|Read the notice in Properties, then select (.+?) in the tree)$', bar)
        m3 = re.search(r'(There is more: (leave the tool, then )?select (a|another) marked row in the tree to read it|The rest is in Properties and at the other marked rows in the tree)$', bar)
        if 'Read the notice in Properties' in bar:
            log.append(f'    Properties: {props(w)}')
        if m:
            if m.group(1):
                acts.append(('key', 'Escape'))
            for part in re.split(r', | and ', m.group(2)):
                acts.append(('show', part))
            acts.append(('rows', m.group(3)))
        elif m2:
            acts.append(('show', m2.group(1)))
            acts.append(('rows', m2.group(2) or m2.group(3)))
        elif m3:
            if m3.group(2):
                acts.append(('key', 'Escape'))
            acts.append(('rows', 'the marked rows'))
        else:
            break
        for kind, what in acts:
            if kind == 'key':
                w.key(what); w.quiet(); log.append(f'  -> Escape: {w.status()}')
            elif kind == 'show':
                w.toggle_part(what); w.quiet(); log.append(f'  -> show {what}: {w.status()}')
            elif kind == 'rows':
                names = marked_rows(w) if 'marked rows' in what else [what]
                for name in names:
                    try:
                        w.row_click(name, prefix=True)
                    except IndexError:
                        log.append(f'  -> NO ROW {name!r}')
                        continue
                    w.quiet()
                    log.append(f'  -> select {name}: {w.status()} || Properties: {props(w)[:160]}')
                    read.append(w.status()); read.append(props(w))
        if m3 or (acts and acts[-1][0] == 'rows'):
            # one round of following; read once more and stop if no direction remains
            continue
    return read


def run(name, fixture, width, hide=(), start=None, rename=None):
    proc, w, doc = F.open_window(name, PARTS / f'{fixture}.solid.unchecked')
    log = [f'== {name}: {fixture} at {width}, hide {list(hide)}, start {start}, rename {rename}']
    try:
        if rename:
            old, new = rename
            w.row_click(old); w.quiet()
            w.type_field('name', new); w.quiet()
            log.append(f'  renamed {old} -> {new}: {w.status()}')
            w.key('Escape'); w.quiet()
        heads = [n.get('name') for n in tree_rows(w) if (n.get('name') or '').startswith('Part ') or (rename and n.get('name') == rename[1])]
        w.resize(width); w.quiet()
        for h in hide:
            w.toggle_part(h); w.quiet()
        if start == 'tool':
            w.press('Fillet'); w.quiet()
        elif start:
            w.row_click(start, prefix=True); w.quiet()
        before = w.status()
        if 'There is more' not in before and 'Show ' not in before and 'Read the notice' not in before and 'The rest is in' not in before:
            log.append(f'  no closing: {before}')
        read = follow(w, log)
        seen = ' '.join(read)
        missing = [k for k, v in PIECES.items() if v not in seen]
        log.append(f'  every notice reached: {not missing} {missing}')
    finally:
        F.close(proc, w, name)
    print('\n'.join(log), flush=True)


if __name__ == '__main__':
    cases = [
        ('H01', 'P6U', 760, ['Part 1'], None, None),
        ('H02', 'P6U', 760, ['Part 2'], None, None),
        ('H03', 'P6U', 760, ['Part 1', 'Part 2'], None, None),
        ('H04', 'P6U', 760, ['Part 1'], 'Union 1', None),
        ('H05', 'P6U', 760, ['Part 2'], 'Linear Pattern 1', None),
        ('H06', 'P6U', 760, ['Part 1'], 'tool', None),
        ('H07', 'P6U', 760, ['Part 1', 'Part 2'], 'tool', None),
        ('H08', 'P6U', 483, ['Part 1'], None, None),
        ('H09', 'P6U', 483, ['Part 1', 'Part 2'], 'tool', None),
        ('H10', 'P6U', 483, ['Part 2'], 'Linear Pattern 1', None),
        ('H11', 'P12', 760, ['Part 1'], None, None),
        ('H12', 'P12', 760, ['Part 1'], 'tool', None),
        ('H13', 'P12', 483, ['Part 1'], None, None),
        ('H14', 'P12U', 760, ['Part 1', 'Part 2'], None, None),
        ('H15', 'P12U', 1000, ['Part 2'], 'Linear Pattern 1', None),
        ('H16', 'P12U', 483, ['Part 1', 'Part 2'], 'tool', None),
        ('H17', 'P6U', 760, ['The housing that holds the long bearing on the left side'], None, ('Part 1', 'The housing that holds the long bearing on the left side')),
        ('H18', 'P6U', 483, ['The housing that holds the long bearing on the left side', 'Part 2'], 'tool', ('Part 1', 'The housing that holds the long bearing on the left side')),
        ('H19', 'P6U', 483, ['A second part with a name long enough to fill the bar alone at this width'], 'Linear Pattern 1', ('Part 2', 'A second part with a name long enough to fill the bar alone at this width')),
        ('H21', 'P6U', 760, ['The housing that holds the long bearing on the left side', 'Part 2'], 'tool', ('Part 1', 'The housing that holds the long bearing on the left side')),
        ('H22', 'P12U', 483, ['Part 1'], 'Union 1', None),
        ('H20', 'P12U', 600, ['Part 1', 'Part 2'], 'Linear Pattern 1', None),
    ]
    only = set(sys.argv[1:])
    for c in cases:
        if not only or c[0] in only:
            try:
                run(*c)
            except Exception as e:
                print('ERR', c[0], e, flush=True)
