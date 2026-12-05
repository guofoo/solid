from pathlib import Path
import sys,os
r=Path(__file__).resolve().parents[1];src=(r/'probes/actual.py').read_text()
exec(compile(src[:src.index("mode=sys.argv[1]")],__file__,'exec'))
panel(r/'side/two-new-roots.solid','Feature 1','two-new-roots-1')
