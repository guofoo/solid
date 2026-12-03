#!/bin/sh
# Nothing lost. Hidden GPU windows in a private data directory. No system file panels.
# The untitled Save reply runs in the window controller without an OS window.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.29.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
cd "$root"
python3 -I - "$out" <<'PY'
from contextlib import contextmanager
import json, os, re, subprocess, sys, tempfile, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

out = Path(tempfile.mkdtemp(prefix='nothing-lost-', dir=Path(sys.argv[1]).resolve()))
app = Path('target/release/solid').resolve()
remote = app.with_name('solid-remote')
data = out/'data'
part = out/'Yesterday.solid'
other = out/'Today.solid'

def wait(read, accepts, name):
    limit = time.monotonic() + HANG_SECONDS
    while True:
        result = read()
        if accepts(result): return result
        if time.monotonic() >= limit: raise AssertionError(f'{name}: {str(result)[-4200:]}')
        time.sleep(.08)

class Window:
    def rc(self, *args):
        return subprocess.check_output([remote, str(self.process.pid), *args], text=True, timeout=HANG_SECONDS)

    def ui(self):
        return self.rc('ui')

    def expect(self, text):
        return wait(self.ui, lambda ui: text in ui, text)

    def press(self, name):
        self.expect(f'button "{name}"')
        assert 'handled:' in self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1'), name

    def title(self, name, dirty=False):
        title = name + (' *' if dirty else '') + ' - Solid'
        wait(lambda: self.rc('ui','find','role=window'), lambda ui: f'window "{title}"' in ui, title)

    def save(self, path):
        self.title(path.name, True)
        self.press('Save'); self.expect('Saved '); self.title(path.name)

    def volume(self):
        ui = wait(self.ui, lambda s: 'mm, volume ' in s and 'checking exact geometry' not in s, 'exact volume')
        return float(re.search(r'mm, volume ([0-9.]+) mm3',ui)[1])

    def frame(self, name):
        dest = out/(name+'.png')
        self.rc('grab', 'out='+str(dest))
        assert dest.stat().st_size > 1000

    def crash(self):
        self.rc('crash')
        assert self.process.wait(timeout=HANG_SECONDS) == 0

@contextmanager
def window(label, path=None, store=data):
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1')
    if store is None: env.pop('SOLID_DATA_DIR', None)
    else: env['SOLID_DATA_DIR'] = str(store)
    w = Window()
    with (out/(label+'.log')).open('w') as log:
        w.process = subprocess.Popen([app,'--remote',*([path] if path else [])],env=env,stdout=log,stderr=log)
        try:
            def ready():
                assert w.process.poll() is None, label
                return subprocess.run([remote,str(w.process.pid),'ui'],text=True,capture_output=True,timeout=HANG_SECONDS)
            wait(ready,lambda r:r.returncode==0 and '3D view' in r.stdout,label)
            w.title(path.name if path else 'Untitled')
            yield w
        finally:
            if w.process.poll() is None: w.rc('quit')
            assert w.process.wait(timeout=HANG_SECONDS) == 0, label

def copies():
    return list(data.glob('recovery/*/document.solid'))

def snapshot(name, count=1):
    def check():
        paths = copies()
        return [p for p in paths if name in [i['name'] for i in json.loads(p.read_bytes())['items']]] if len(paths)==count else []
    return wait(check, bool, f'{count} copies including {name}')[0]

def no_copies():
    wait(copies, lambda p: not p, 'retire recovery copy')

with window('named', part) as w:
    w.press('Box'); w.save(part)
    original = part.read_bytes()
    w.press('Cylinder')
    volume = w.volume()
    copy = snapshot('Cylinder 1')
    assert copy.parent != part.parent and part.read_bytes()==original
    w.crash()
with window('offered', part) as w:
    w.expect('Recover Yesterday.solid from')
    w.frame('recovery-offer')
    w.press('Open Recovered'); w.expect('Opened recovered document with unsaved changes')
    w.press('Cylinder 1')
    assert w.volume()==volume and part.read_bytes()==original
    w.save(part); no_copies()
    assert 'Cylinder 1' in part.read_text()
print(f'ok   named recovery restored {volume} mm3 and saved to the original path', flush=True)

with window('untitled') as first:
    first.press('Sphere')
    sphere = first.volume()
    one = snapshot('Sphere 1')
    with window('other-untitled') as second:
        second.press('Cone')
        two = snapshot('Cone 1',2)
        assert two!=one and 'Open Recovered' not in second.ui()
        second.crash()
    assert one.exists() and two.exists()
    with window('discard-other') as third:
        third.expect('Recover Untitled from')
        third.press('Discard')
        third.expect('Click Discard again')
        assert one.exists() and two.exists()
        third.press('Discard')
        third.expect('Discarded the recovery copy')
        assert one.exists() and not two.exists()
    first.crash()
with window('recover-untitled') as w:
    w.press('Open Recovered'); w.expect('Opened recovered document with unsaved changes')
    w.title('Untitled', True)
    w.press('Sphere 1'); assert w.volume()==sphere
    w.frame('recovered-untitled')
    # Remote close exercises the normal unsaved-close guard.
    w.rc('close'); w.expect('Save changes before closing?'); assert copies()
    # The window closes on this press, so its reply may never come: the exit is the answer.
    w.expect('button "Do Not Save"')
    subprocess.run([remote, str(w.process.pid), 'ui', 'act', 'q=role=button name="Do Not Save"', 'press'], capture_output=True, timeout=HANG_SECONDS)
    assert w.process.wait(timeout=HANG_SECONDS)==0
no_copies()
print('ok   two untitled documents, live owner excluded, two-press Discard and clean close', flush=True)

with window('second-file',other) as w:
    w.press('Box'); w.save(other)
    w.press('Recent'); ui=w.expect(f'button "{part.name}"')
    assert ui.index(f'button "{other.name}"') < ui.index(f'button "{part.name}"')
    w.frame('recent')
    w.press('Recent')
    w.press('Torus'); snapshot('Torus 1')
    w.press('Recent'); w.press(part.name); w.expect('Click the recent document again')
    assert copies()
    w.press(part.name); w.expect('Opened Yesterday.solid'); no_copies()
    w.press('Cylinder 1'); assert w.volume()==volume
other.unlink()
with window('missing-recent') as w:
    w.press('Recent')
    missing = f'Remove {other.name} (gone)'
    w.expect(f'button "{missing}"')
    w.frame('recent-missing')
    w.press(missing)
    wait(w.ui, lambda ui: f'button "{missing}"' not in ui, 'missing entry removed')
    w.press(part.name); w.expect('Opened Yesterday.solid')
print('ok   Recent order, guarded Open, missing file and removal', flush=True)

# The observing window starts before the crash. Recent must find the newer
# backup when it opens the file, including the normal second-instance warning.
with window('already-running') as viewer:
    with window('late-orphan',part) as writer:
        writer.expect('Opened Yesterday.solid'); writer.press('Torus'); snapshot('Torus 1')
        writer.crash()
    with window('holding-original',part) as holder:
        holder.expect('Opened Yesterday.solid')
        viewer.press('Recent'); viewer.press(part.name)
        viewer.expect('is already open in another copy')
        viewer.press('Open Anyway'); viewer.expect('Opened Yesterday.solid')
        viewer.expect('Recover Yesterday.solid from'); viewer.press('Open Recovered')
        viewer.expect('is already open in another copy')
        viewer.press('Cancel'); viewer.expect('Open cancelled')
        assert copies() and 'button "Torus 1"' not in viewer.ui()
        viewer.press('Open Recovered'); viewer.press('Open Anyway')
        viewer.expect('Opened recovered document with unsaved changes'); viewer.press('Torus 1')
        assert viewer.volume()>0
        wait(holder.ui, lambda ui: 'button "Open Recovered"' not in ui, 'live recovery withdrawn')
no_copies()
print('ok   newer copy offered on Recent Open, original lock respected on recovery', flush=True)

blocked=out/'unwritable'
blocked.mkdir()
blocked.chmod(0o500)
try:
    store = blocked
    if os.access(blocked, os.W_OK):
        # An elevated test runner may bypass mode bits. A regular file still
        # exercises an unavailable storage path deterministically.
        store = out/'not-a-directory'
        store.write_text('Unavailable test storage')
    with window('recovery-unavailable',part,store) as w:
        w.press('Box'); w.expect('Could not write the recovery copy')
        w.save(part)
        assert 'Box 2' in part.read_text()
finally:
    blocked.chmod(0o700)
with window('ordinary-remote',store=None) as w:
    w.press('Recent'); w.expect('Recent is off for this remote window')
print('ok   failed recovery still allows Save; ordinary --remote keeps no personal history', flush=True)
print(f'Frames and private data: {out}', flush=True)
PY
TMPDIR=$(cd "$out" && pwd) CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} cargo test --release --offline -p solid --bin solid working_files::tests::recovered_untitled_save_uses_the_picker_reply_and_retires_only_after_publication -- --exact
echo "PASS   untitled Save used the window controller with a substitute picker reply"
demo_passed
