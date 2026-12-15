from pathlib import Path
import os,subprocess,shutil,difflib
s=Path(os.environ['S'])
os.chdir(s/'private')
orig={}
def edit(file,old,new):
    p=Path(file)
    t=p.read_text()
    assert t.count(old)==1,old
    orig.setdefault(p,t)
    p.write_text(t.replace(old,new))
try:
    edit('app/src/main.rs','&& !self.request_window_close(cx) => request.accept_close.set(false),','''=> {
                    let answer=self.request_window_close(cx);
                    eprintln!("BH native close accepted={answer} modified={} waiting={:?} asking={} status={:?}",self.s.is_modified(),self.s.unchecked_editor(),self.close_prompt.is_some(),self.status_text());
                    request.accept_close.set(false);
                },''')
    edit('app/src/close_prompt.rs','self.ui.window(cx, ids!(main_window)).close(cx);','eprintln!("BH prompt would close");')
    edit('crates/viewport/src/view/drag.rs','let second = self.taps.press(tap_count);','let second = self.taps.press(tap_count); eprintln!("BH tap {at:?} platform={tap_count} double={second}");')
    edit('crates/viewport/src/view/drag.rs','self.counted = 0;','eprintln!("BH forget {}",self.counted); self.counted = 0;')
    (s/'diagnostic.diff').write_text(''.join(''.join(difflib.unified_diff(t.splitlines(True),p.read_text().splitlines(True),str(p),str(p))) for p,t in orig.items()))
    subprocess.run(['bash',s/'time-run','diagnostic-build','cargo','build','--release','--offline','-p','solid'],check=True)
    (s/'diagnostic').mkdir(exist_ok=True)
    shutil.copy2('target/release/solid',s/'diagnostic/solid')
    shutil.copy2(Path(os.environ['W'])/'target/release/solid-remote',s/'diagnostic/solid-remote')
finally:
    for p,t in orig.items(): p.write_text(t)
