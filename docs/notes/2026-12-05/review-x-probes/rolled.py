# Review X: the designer's file, rolled back to before Circular Pattern 1; its row's fields. Both builds.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
p = copyof('rolled', '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid')
with opened(p, 'rolled') as w:
    w.expect('button "Circular Pattern 1'); rcrow(w, 'Circular Pattern 1'); w.menu('Roll Back'); w.settled()
    w.pressp('Circular Pattern 1'); w.settled()
    print('ROLLED', w.status(), '| fields', fields(w.ui())[:5], '| buttons', [b for b in w.buttons() if b in ('Use Pick', 'Choose axis', 'Roll Forward')])
