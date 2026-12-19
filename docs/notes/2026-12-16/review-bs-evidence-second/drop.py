from run import *
import difflib
def change(target,label,changes):
    f=here/(label+'.diff')
    with f.open('w') as file:
        for name,edit in changes.items():
            before=(target/name).read_text()
            after=edit(before)
            assert after!=before
            file.writelines(difflib.unified_diff(before.splitlines(True),after.splitlines(True),'a/'+name,'b/'+name))
    apply(target,f)
    return f
if __name__=='__main__':
    if not project.exists():archive(project,'57b146fa')
    bar='app/src/refresh.rs'
    hand='app/src/editor_entry.rs'
    off=lambda t:t.replace('if self.s.entry_projection_changed(id) {','if false {')
    retry='bs_reenter_after_cancelled_recovery'
    for label,query,changes in [
        ('busy','bs_escape_while_save_owns_status',{bar:lambda t:t.replace('if let Some(end) = self.entry_end {','if let Some(end) = self.entry_end.filter(|_| self.s.file.is_none()) {')}),
        ('report','every_end_with_every_bar_reply',{bar:lambda t:t.replace('fn build_status(&mut self, cx: &mut Cx, detail: String) {','fn build_status(&mut self, cx: &mut Cx, detail: String) { self.entry_end = None;')}),
        ('skip',retry,{hand:off}),
        ('live',retry,{hand:off,'app/src/replies.rs':lambda t:subprocess.check_output(['git','show','546a5611:app/src/replies.rs'],text=True)}),
        ('reader','every_reader_of_a_tap_count',{'crates/viewport/src/view/drag.rs':lambda t:t+'\nfn reviewer_extra(taps: u32) -> bool { taps == 2 }\n'})]:
        for name in changes:assert (root/name).read_bytes()==(project/name).read_bytes()
        path=change(project,label,changes)
        try:
            assert timed(label,binary+[query,'--nocapture'],project)==101
            assert '0 passed; 1 failed' in (here/(label+'.txt')).read_text()
        finally:apply(project,path,True)
        for name in changes:assert (root/name).read_bytes()==(project/name).read_bytes()
