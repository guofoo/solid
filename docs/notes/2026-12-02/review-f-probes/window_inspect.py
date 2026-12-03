from window_common import *
p=out/'knob-inspect.solid';shutil.copy(root/'tools/gate/parts/knob2.solid',p)
with opened(p,'inspect') as w:
 pattern_row(w)
 print('\n'.join(fields(w)),flush=True)
 w.expect('still being built')
 print('\n'.join(fields(w)),flush=True)

