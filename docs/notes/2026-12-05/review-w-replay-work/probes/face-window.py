import os,sys
from pathlib import Path
r=Path(__file__).resolve().parents[1];old=r.parent
s=(old/'probes/pick.py').read_text().replace("s=(o/'probes/window.py').read_text()",'''s=(o.parent/'probes/window.py').read_text().replace("root.parent/'gate/target/release/solid'","Path('/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid')")''').replace("str(o/'parts/ball-trim-pole.solid')","str(o.parent/'parts/ball-trim-pole.solid')")
exec(compile(s,__file__,'exec'))
