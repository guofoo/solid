from pathlib import Path
import sys
p=Path(sys.argv[1])/'src/kernel.rs'
a='offset_close_inset_loop_gaps: true,'
text=p.read_text()
assert text.count(a)==1
p.write_text(text.replace(a,a.replace('true','false')))
