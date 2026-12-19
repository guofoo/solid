"""Apply or restore one take-out in the private copy (never the worktree).
Usage: python3 takeout.py apply T1 | restore | check"""
import sys, shutil
from pathlib import Path
COPY = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv/copy/head')
PRISTINE = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv/copy/pristine')
FILES = ['app/src/panel_text.rs', 'app/src/main.rs', 'app/src/patterns.rs', 'app/src/actions.rs']

EDITS = {
    # T1: an empty operation counts as an edit again (round 3's "any change counts").
    'T1': [('app/src/panel_text.rs',
            "        if !inserted && before == after { return; }",
            "        if !inserted && before == after { self.edited.set(true); return; }")],
    # T2: the field's Undo and Redo count as putting characters in.
    'T2': [('app/src/panel_text.rs',
            "                            // A cut, Backspace, Delete, Undo or Redo.\n                            _ => false,",
            "                            Event::KeyDown(k) if k.key_code == KeyCode::KeyZ => true,\n                            // A cut, Backspace, Delete, Undo or Redo.\n                            _ => false,")],
    # T3: names before the construction word are left whole.
    'T3': [('app/src/patterns.rs',
            "    if word.is_empty() { return (name.into(), source.into()); }",
            "    if word.is_empty() || true { return (name.into(), source.into()); }")],
    # T4: the three other hand-overs bypass the door again.
    'T4': [('app/src/main.rs',
            "                } else { self.dispatch_panel_event(cx, event); }\n                return;",
            "                } else { self.ui.handle_event(cx, event, &mut Scope::empty()); }\n                return;"),
           ('app/src/main.rs',
            "                else { self.dispatch_panel_event(cx, event); }",
            "                else { self.ui.handle_event(cx, event, &mut Scope::empty()); }"),
           ('app/src/main.rs',
            "            if key.key_code == KeyCode::Escape && self.s.editor.as_ref().is_some_and(|e| e.drag.is_some()) {\n                self.dispatch_panel_event(cx, event);",
            "            if key.key_code == KeyCode::Escape && self.s.editor.as_ref().is_some_and(|e| e.drag.is_some()) {\n                self.ui.handle_event(cx, event, &mut Scope::empty());")],
    # T5: the general rule on Changed is taken out.
    'T5': [('app/src/actions.rs',
            "        self.note_panel_changes(cx, actions);\n",
            "")],
}


def restore():
    for f in FILES:
        shutil.copyfile(PRISTINE / f, COPY / f)


if __name__ == '__main__':
    if not PRISTINE.exists():
        for f in FILES:
            (PRISTINE / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(COPY / f, PRISTINE / f)
    cmd = sys.argv[1]
    if cmd == 'restore':
        restore()
    elif cmd == 'apply':
        restore()
        for f, old, new in EDITS[sys.argv[2]]:
            p = COPY / f
            s = p.read_text()
            assert s.count(old) == 1, (sys.argv[2], f, s.count(old))
            p.write_text(s.replace(old, new))
        print('applied', sys.argv[2])
    for f in FILES:
        same = (COPY / f).read_bytes() == (PRISTINE / f).read_bytes()
        print(f, 'pristine' if same else 'CHANGED')
