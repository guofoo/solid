from run import *
import difflib
source=here.parent.parent/'gatefew1/stage2/round2'
tree='two_presses_on_the_same_thing'
words='waiting_words_last_exactly'
queries={'mode':tree,'identity':tree,'genuine':tree,'guard':'every_reader_of_a_tap_count','view':'two_presses','document':'two_presses_in_the_document_view','receipt':words,'reason':words,'prefix':words,'live':words,'fit':words,'escape':'escape_ends_only','recovery':'a_recovered_projection','rim':'the_rim_window','repeat':'entry_by_answer_by_input_order'}
for label in sys.argv[1:] or queries:
    delta=here/('remove-'+label+'.diff')
    if label=='repeat':
        path='app/src/editor_entry.rs'
        current=(project/path).read_text()
        changed=current.replace('let Some(reason) = self.s.entry_ended(entry) else { return };','let Some(reason) = self.s.entry_ended(entry) else { return self.cancel_entry(cx, "Edit Sketch cancelled") };')
        assert changed!=current
        delta.write_text(''.join(difflib.unified_diff(current.splitlines(True),changed.splitlines(True),'a/'+path,'b/'+path)))
    else:delta.write_bytes((source/('out-'+label+'.diff')).read_bytes())
    path=delta.read_text().splitlines()[0].split(' a/')[1]
    assert (project/path).read_bytes()==(root/path).read_bytes()
    apply(project,delta)
    try:
        code=timed('remove-'+label,(viewport+['--'] if label=='view' else binary)+[queries[label],'--nocapture'],project)
        print(label,[l[:135] for l in (here/('remove-'+label+'.txt')).read_text().splitlines() if 'panicked at' in l or ' red' in l][:6],flush=True)
    finally:apply(project,delta,True)
    assert (project/path).read_bytes()==(root/path).read_bytes()
