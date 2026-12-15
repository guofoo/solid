from pathlib import Path
import os,sys,subprocess as sp
dest=Path(__file__).parent
def command(*args):return sp.check_output(args,text=True).strip()
def epoch():return int(command('/bin/date','+%s'))
assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
assert command('git','branch','--show-current')=='barfit4'
def takeout(name,file,old,new,filters):
 assert not command('git','status','--short')
 source=Path('app/src')/file
 before=source.read_text()
 assert before.count(old)==1,(name,old)
 start=epoch()
 print(command('/bin/date'),name,flush=True)
 try:
  source.write_text(before.replace(old,new))
  output=dest/('without-'+name+'.txt')
  with output.open('w') as out:
   result=sp.run(['cargo','test','--release','--offline','-p','solid','--',*filters,'--nocapture'],stdout=out,stderr=sp.STDOUT)
 finally:
  source.write_text(before)
  assert not command('git','status','--short')
 elapsed=epoch()-start
 with (dest/'runs').open('a') as counts:print('without-'+name,result.returncode,elapsed,file=counts)
 words=output.read_text()
 print(elapsed,'seconds', [s for s in words.splitlines() if s.startswith(('test result:','closing:','finish:'))],flush=True)
 assert 'test result: FAILED' in words and result.returncode==101
which=sys.argv[1:]
def active(name):return not which or name in which
closing=['bar_answers::every_omission']
finish=['bar_answers::finish::']
receipts=['finish::reach_table::']
if active('marks'):takeout('marks','object_list.rs','ids!(notice_mark)).set_visible(cx, row.notice);','ids!(notice_mark)).set_visible(cx, false);',closing)
if active('closing'):takeout('closing','refresh.rs','then(|| self.closing(rows))','then_some(STATUS_MORE)',closing)
if active('prompt'):takeout('prompt','state.rs','row.prompt = Some(prompt);','row.prompt = None;',closing)
if active('lifetime'):takeout('lifetime','refresh.rs','let closing;','self.end_sketch_answer(cx);\n        let closing;',finish)
if active('row'):takeout('row','sketch_ui.rs','self.queue_sketch_hint(cx, summary);','self.queue_sketch_hint(cx, summary); if self.edit_status.as_ref().is_some_and(|e| e.answer != summary) { return; }',finish)
if active('face'):takeout('face','replies.rs','self.show_edit_status(cx);','let only = edit.answer.clone(); self.show_status_keeping(cx, &only, None);',finish)
if active('next'):takeout('next','main.rs','self.end_sketch_answer(cx);','()',finish)
if active('run'):takeout('run','finish.rs','Created {name}, which runs on','Created {name}. {name} runs on',receipts)
if active('unknown'):takeout('unknown','finish.rs','Created {}. The run round','Created {0}. The run of {0} round',receipts)
