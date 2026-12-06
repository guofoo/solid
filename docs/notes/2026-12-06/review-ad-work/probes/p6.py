# Step 6 of review AD: the bracket on the hidden window. python3 -I p6.py <bindir> <label> <scenario>
import sys, os, re, shutil, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from w import W, S
bindir, label, scen = sys.argv[1], sys.argv[2], sys.argv[3]
src = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-7/bracket.solid' if scen not in ('two', 'two2') else S + ('/files-two-parts.solid' if scen == 'two' else '/files-two-brackets.solid')
work = f'{S}/files/{label}-{scen}'
os.makedirs(work, exist_ok=True)
path = f'{work}/bracket.solid'
shutil.copy(src, path)
commit = subprocess.run(['git', '-C', '/Users/edwardtan/git/solid-new/.worktrees/audit', 'rev-parse', 'HEAD'], text=True, capture_output=True).stdout.strip()
print(f'# {label} {scen}: binary {bindir}/solid (worktree HEAD {commit} for the branch build; main-bin-bc746045 for main)', flush=True)
w = W(bindir, path, f'{work}/app.log')

def texts():
    return re.findall(r'static_text "([^"]*)"', w.ui())

def show(what):
    seq = w.settle()
    print(f'\n## {what}\nstatus sequence: {seq}\nrows: {w.rows()}', flush=True)

def props(what):
    print(f'-- {what}: texts: {texts()}', flush=True)

def size(text):
    nodes = w.rc('ui', 'find', 'role=text_field')
    print('text fields:', nodes.strip().splitlines()[:6], flush=True)
    w.field(1, text, enter=True)

try:
    show('opened')
    if scen == 'rolled':
        w.press('Cut 1'); w.settle(10); w.press('Roll Back'); show('rolled back at Cut 1')
        w.press('Chamfer 1'); w.settle(10); size('15'); show('Chamfer 1 typed 15 (rolled back)')
        failed = [r for r in w.rows() if r.startswith('Chamfer 1')][0]
        w.press(failed); show(f'selected {failed}'); props('properties')
        w.press('Roll Forward'); show('Roll Forward')
        w.press('Undo'); show('Undo')
        w.press('Undo'); show('Undo again')
    elif scen == 'plain':
        w.press('Chamfer 1'); w.settle(10); size('15'); show('Chamfer 1 typed 15 (not rolled back)')
        failed = [r for r in w.rows() if r.startswith('Chamfer 1')][0]
        w.press(failed); show(f'selected {failed}'); props('properties')
        w.press('Undo'); show('Undo')
    elif scen == 'two':
        w.press('Chamfer 1 (failed)'); show('selected Chamfer 1 (failed)')
        w.press('Fillet 2 (failed)'); show('selected Fillet 2 (failed)')
    elif scen == 'edges':
        w.press('Fillet 1'); w.settle(10); w.press('Edges'); show('Edges (Edit Edges) on Fillet 1')
        w.press('Chamfer 1'); w.settle(10); props('Chamfer 1 pressed with Edit Edges open')
        size('15'); show('Chamfer 1 typed 15 with Edit Edges open')
        props('after')
finally:
    w.quit()
    print('# quit', flush=True)
