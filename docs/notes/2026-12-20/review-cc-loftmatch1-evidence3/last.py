import os
from pathlib import Path
p=Path("review_cc3_probe.rs")
s=p.read_text().replace('for n in 2..=if mode()=="main"{2}else{4}', 'for n in (if mode()=="main"&&env::var("LONG").is_ok(){3}else{2})..=(if mode()=="main"&&env::var("LONG").is_err(){2}else{4})')
p.write_text(s)
