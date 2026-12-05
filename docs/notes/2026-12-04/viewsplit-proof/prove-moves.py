#!/usr/bin/env python3
"""Compare Rust item inventories across the viewport split, independent of its generator."""
from collections import Counter, defaultdict
from dataclasses import dataclass
import difflib
from pathlib import Path
import re
import subprocess
import sys

BASE = sys.argv[1] if len(sys.argv) > 1 else 'df408cd4'
VIEW = 'crates/viewport/src/view'
TOKEN = re.compile(r'''
    //[^
]* | /\*.*?\*/ |
    (?:br|r)(?P<hashes>\#*)" .*? " (?P=hashes) |
    (?:b|c)?"(?:[^"\\]|\\.)*" |
    b?'(?:[^'\\\n]|\\(?:u\{[\da-fA-F]+\}|x[\da-fA-F]{2}|.))' |
    \w+ | [^\s]
''', re.VERBOSE | re.DOTALL)
DELIMITERS = {'(': ')', '[': ']', '{': '}'}

def git(*args):
    return subprocess.check_output(['git', *args], text=True)

@dataclass
class Source:
    path: str
    contents: str

    def __post_init__(self):
        self.lines = self.contents.splitlines()
        self.tokens = []
        self.line_numbers = []
        line, previous = 1, 0
        for match in TOKEN.finditer(self.contents):
            line += self.contents.count('\n', previous, match.start())
            self.tokens.append(match[0])
            self.line_numbers.append(line)
            previous = match.start()
        self.ends = {}
        stack = []
        for i, token in enumerate(self.tokens):
            if token in DELIMITERS:
                stack.append(i)
            elif token in DELIMITERS.values():
                begin = stack.pop()
                assert DELIMITERS[self.tokens[begin]] == token, self.at(i)
                self.ends[begin] = i
        assert not stack, self.path

    def at(self, i):
        return f'{self.path}:{self.line_numbers[i]}'

    def line(self, i):
        return self.lines[self.line_numbers[i] - 1].strip()

class Inventory:
    def __init__(self, sources):
        self.items = defaultdict(list)
        self.wrappers = defaultdict(list)
        self.wiring = defaultdict(list)
        for source in sources:
            self.visit(source, 0, len(source.tokens))

    def visit(self, source, begin, end, context=()):
        tokens = source.tokens
        i = begin
        while i < end:
            start = i
            # Keep leading attributes and comments in the item's comparison.
            while i < end and (tokens[i].startswith(('//', '/*')) or tokens[i] == '#'):
                if tokens[i] != '#':
                    i += 1
                else:
                    opening = i + 2 if tokens[i + 1] == '!' else i + 1
                    assert tokens[opening] == '[', source.at(i)
                    i = source.ends[opening] + 1
            if i == end:
                self.items[(*context, 'trailing comments')].append((source, tuple(range(start, end)), {}))
                break
            vis_start = i
            ignored = {}
            if tokens[i] == 'pub':
                i += 1
                if tokens[i] == '(':
                    stop = source.ends[i] + 1
                    if tokens[i + 1:stop - 1] == ['super']:
                        ignored[vis_start] = tuple(tokens[vis_start:stop])
                    i = stop
            kind = tokens[i]
            name = tokens[i + 1]
            standalone_use = (kind == 'use' or kind == 'mod' and tokens[i + 2] == ';'
                              or kind in {'include', 'viewport_semantics'} and name == '!')
            cursor = i
            body = None
            while cursor < end:
                token = tokens[cursor]
                if token == ';':
                    stop = cursor + 1
                    break
                if token in DELIMITERS:
                    close = source.ends[cursor]
                    if token == '{' and (kind in {'enum', 'fn', 'impl', 'mod', 'struct', 'trait'} or name == '!'):
                        body = cursor
                        stop = close + 1
                        if stop < end and tokens[stop] == ';':
                            stop += 1
                        break
                    cursor = close
                cursor += 1
            else:
                raise AssertionError(f'unparsed item at {source.at(i)} {kind} {name}')

            if standalone_use:
                self.wiring[tuple(tokens[start:stop])].append((source, start, stop))
            elif kind == 'macro_rules' and tokens[i + 2] == 'viewport_semantics':
                arm = body + 5
                assert tokens[body + 1:arm + 1] == ['(', ')', '=', '>', '{']
                tail = source.ends[arm] + 1
                assert tokens[tail:stop] == [';', '}']
                self.wiring[tuple(tokens[i:arm + 1])].append((source, i, arm + 1))
                self.wiring[tuple(tokens[tail:stop])].append((source, tail - 1, stop))
                owner = ('impl', 'Widget', 'for', 'SolidViewport')
                self.visit(source, arm + 1, source.ends[arm], (*context, owner))
            elif kind in {'impl', 'mod', 'trait'} and body is not None:
                owner = tuple(tokens[start:body])
                # Multiple impls or test modules can share a header after the split.
                self.wrappers[(*context, owner)].append((source, i))
                self.visit(source, body + 1, source.ends[body], (*context, owner))
            else:
                if kind == 'struct' and body is not None:
                    # Visibility is the only allowed edit to moved fields.
                    field = body + 1
                    while field < source.ends[body]:
                        if tokens[field:field + 4] == ['pub', '(', 'super', ')']:
                            ignored[field] = tuple(tokens[field:field + 4])
                            field += 4
                        elif tokens[field] in DELIMITERS:
                            field = source.ends[field] + 1
                        else:
                            field += 1
                dropped = {j for k, span in ignored.items() for j in range(k, k + len(span))}
                kept = tuple(j for j in range(start, stop) if j not in dropped)
                label = kind if name == '!' else f'{kind} {name}'
                self.items[(*context, label)].append((source, kept, ignored))
            i = stop

def compare(before, after):
    problems = []
    visibility = []
    wiring = []
    matched = Counter()
    from_view = Counter()
    for key in before.items.keys() | after.items.keys():
        a = before.items.get(key, [])
        b = after.items.get(key, [])
        label = key[-1]
        if len(a) != 1 or len(b) != 1:
            problems.append(f'{label}: expected one definition on each side, got '
                            f'{[s.at(t[0]) for s,t,_ in a]} and {[s.at(t[0]) for s,t,_ in b]}')
            continue
        (old, old_indices, old_vis), (new, new_indices, new_vis) = a[0], b[0]
        old_tokens = [old.tokens[i] for i in old_indices]
        new_tokens = [new.tokens[i] for i in new_indices]
        if old_tokens != new_tokens:
            problems.append(f'{label}: {old.at(old_indices[0])} → {new.at(new_indices[0])}\n' +
                            '\n'.join(difflib.unified_diff(old_tokens, new_tokens, n=4)))
            continue
        kind = 'method' if len(key) > 1 and key[0][0] == 'impl' else 'item'
        matched[kind] += 1
        if old.path == VIEW + '.rs':
            from_view[kind] += 1
        peers = dict(zip(new_indices, old_indices))
        for new_index in sorted(new_vis):
            new_peer = new_index + len(new_vis[new_index])
            old_index = peers[new_peer]
            preceding = old_index - len(new_vis[new_index])
            if old_vis.get(preceding) == new_vis[new_index]:
                continue
            visibility.append((old.path, old.line_numbers[old_index],
                               f'{old.at(old_index)} → {new.at(new_index)}  {new.line(new_index)}'))
        if len(old_vis) > len(new_vis):
            problems.append(f'{label}: visibility removed at {old.at(old_indices[0])}')

    for key in before.wrappers.keys() ^ after.wrappers.keys():
        problems.append(f'wrapper missing or added: {key}')
    for tokens in before.wiring.keys() | after.wiring.keys():
        removed = list(before.wiring.get(tokens, []))
        added = list(after.wiring.get(tokens, []))
        # Pair unchanged imports in the same file first, then pair moves.
        for old_location in removed[:]:
            same_file = next((loc for loc in added if loc[0].path == old_location[0].path), None)
            if same_file is not None:
                removed.remove(old_location)
                added.remove(same_file)
        overlap = min(len(removed), len(added))
        for sign, entries in [('-', removed[overlap:]), ('+', added[overlap:])]:
            for source, start, stop in entries:
                for line in range(source.line_numbers[start], source.line_numbers[stop-1] + 1):
                    wiring.append((source.path, line, f'{sign} {source.path}:{line}  {source.lines[line-1].strip()}'))
    for heading, entries in [('Visibility', visibility), ('Module and import wiring', wiring)]:
        print(f'{heading} ({len(entries)} lines)')
        for _, _, entry in sorted(entries):
            print(entry)
    print('Impl and inline module headers matched. Members checked across split blocks.')
    for problem in sorted(problems):
        print('UNMATCHED', problem)
    print(f'{matched["item"]} items and {matched["method"]} methods matched exactly once, '
          f'{len(problems)} unmatched')
    print(f'Original view.rs contributed {from_view["item"]} items and {from_view["method"]} methods.')
    return bool(problems)

old_paths = [p for p in git('ls-tree', '-r', '--name-only', BASE, VIEW + '.rs', VIEW).splitlines() if p.endswith('.rs') and Path(p).parent in {Path(VIEW).parent, Path(VIEW)}]
new_paths = [VIEW + '.rs', *map(str, sorted(Path(VIEW).glob('*.rs')))]
before = Inventory([Source(path, git('show', f'{BASE}:{path}')) for path in old_paths])
after = Inventory([Source(path, Path(path).read_text()) for path in new_paths])
sys.exit(compare(before, after))
