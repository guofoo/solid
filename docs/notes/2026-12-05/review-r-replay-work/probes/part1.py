"""Review R, part 1: the six findings of review N replayed on the hidden window of holes6."""
import sys
from terraces import run as terrace
from terrace_ui import run as terrace_ui
import seat, seat_matrix, placed_step, tolerance, side, nested
from design import wrap
which=sys.argv[1:]
if 'n6' in which:
    for op in ('Linear','Mirror','Circular'):
        wrap(terrace,'one',0,op); wrap(terrace,'face',0,op)
    wrap(terrace_ui)
if 'n2' in which:
    for kind in ('Counterbore','Countersink'): wrap(seat.run,kind,28)
    wrap(seat.real)
    for place in ('outside','slot'):
        for kind in ('bore','sink'):
            for depth in ('blind','next'):
                wrap(seat_matrix.run,place,kind,depth,'Linear')
if 'n9' in which:
    for x in (201000.,1000000.):
        for rise in (.0002,.002): wrap(placed_step.case,x,rise)
if 'n3' in which:
    for r,h in ((50.,1000.),(5.,200.)):
        for d in (.00001,.0000011,.000001): wrap(tolerance.run,r,h,d)
if 'n1' in which: wrap(side.run)
if 'n4' in which: wrap(nested.legacy,False,True)
