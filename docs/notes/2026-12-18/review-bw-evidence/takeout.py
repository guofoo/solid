from pathlib import Path
import subprocess, os, sys, difflib, re
B = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw')
C = B / 'copy'
TREE = '/Users/edwardtan/git/solid-new/.worktrees/new/trialD'
env = dict(os.environ, CARGO_BUILD_JOBS='4', RUST_TEST_THREADS='4', CARGO_TARGET_DIR=str(C / 'target'))

def now(): return int(subprocess.check_output(['date', '+%s']))

def run(label, filters):
    out = B / ('out-' + label + '.txt')
    cmd = ['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--'] + filters + ['--nocapture']
    with out.open('w') as s:
        print(' '.join(cmd), file=s, flush=True)
        subprocess.run(['date'], stdout=s)
        start = now()
        r = subprocess.run(cmd, cwd=C, env=env, stdout=s, stderr=subprocess.STDOUT)
        end = now()
        subprocess.run(['date'], stdout=s)
        print('exit', r.returncode, 'seconds', end - start, file=s, flush=True)
    text = out.read_text()
    totals = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', text)
    line = '\t'.join(map(str, (label, r.returncode, totals, end - start, ' '.join(filters))))
    with (B / 'ledger.tsv').open('a') as f: print(line, file=f)
    print(line, flush=True)
    return r.returncode

def head(name):
    return subprocess.check_output(['git', 'show', '971f7e56:' + name], text=True, cwd=TREE)

def probe(label, name, old, new, filters):
    f = C / name
    original = f.read_text()
    assert original == head(name) or name.endswith('tests.rs'), name
    assert original.count(old) == 1, (label, original.count(old))
    changed = original.replace(old, new, 1)
    (B / ('out-' + label + '.diff')).write_text(''.join(difflib.unified_diff(original.splitlines(True), changed.splitlines(True), 'a/' + name, 'b/' + name)))
    try:
        f.write_text(changed)
        run(label, filters)
    finally:
        f.write_text(original)
    assert f.read_text() == original
    print('restored', label, flush=True)

BAR = 'app/src/refresh.rs'
PLAN = 'app/src/combine.rs'
PROBES = {
    # The engineer's four take-outs, made again here.
    'cap': (BAR, 'Some(end) => self.fit_entry_end(said, &fitted, end, &mut fits),', 'Some(_) => cap_status(&fitted, &mut fits),', ['bs3_shown_end']),
    'cap483': (BAR, 'Some(end) => self.fit_entry_end(said, &fitted, end, &mut fits),', 'Some(end) if width != 461. => self.fit_entry_end(said, &fitted, end, &mut fits), Some(_) => cap_status(&fitted, &mut fits),', ['reviewers_paths_as_shown']),
    'wide': (PLAN, '''        let current = self.doc.sketch_projection_query(id, &[], &self.rolled_rows(), &self.history.omitted_items());''',
             '''        let current = self.doc.item(id).and_then(|item| self.nested_recipe(item, &self.history.omitted_items()));
        if true { return self.nested_builds.submitted.iter().flatten().find(|r| r.0 == id).map(|r| &r.1) != current.as_ref(); }''', ['jobs_at_opening']),
    'narrow': (PLAN, 'old.frame != now.frame || followed.ne(&now.stocks)', 'old.frame != now.frame || followed.map(|s| s.owner).ne(now.stocks.iter().map(|s| s.owner))', ['jobs_at_opening']),
    # Mine: the path not shortened in its middle (only the cut before the end).
    'nomiddle': (BAR, 'if let Some((path, name)) = saved.and_then(|p| Some((p, p.rsplit_once(\'/\')?.1))) {', 'if let Some((path, name)) = saved.and_then(|p| Some((p, p.rsplit_once(\'/\')?.1))).filter(|_| false) {', ['every_end_as_shown', 'reviewers_paths_as_shown']),
    # Mine: a lost first row no longer special: its text is dropped.
    'firstrow': (BAR, 'let lost_first_row = before.is_empty() && !said.starts_with(end);', 'let lost_first_row = false;', ['every_end_as_shown', 'bar_fit::', 'endings::']),
    # Mine: the filter of followed owners removed (every old stock compared).
    'nofilter': (PLAN, 'let followed = old.stocks.iter().filter(|s| links.sources.iter().any(|&(_, owner)| owner == s.owner));', 'let followed = old.stocks.iter();', ['jobs_at_opening']),
}

if __name__ == '__main__':
    for label in sys.argv[1:]:
        name, old, new, filters = PROBES[label]
        probe(label, name, old, new, filters)
