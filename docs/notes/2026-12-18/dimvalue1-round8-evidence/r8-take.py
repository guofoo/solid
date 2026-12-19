import subprocess as sp
from pathlib import Path
root=Path(__file__).parent
def clean():
 assert not sp.check_output(['git','status','--short']).strip()
def run(name,files,target,expected):
 clean()
 before={p:p.read_text() for p in files}
 try:
  for p,s in files.items():p.write_text(s)
  (root/(name+'.diff')).write_bytes(sp.check_output(['git','diff']))
  result=sp.run(['bash',str(root/'measure.sh'),name,'cargo','test','--release','--offline','-p','solid','--',target,'--nocapture'])
  data=(root/(name+'.out')).read_text()
  assert result.returncode==101 and 'test result: FAILED.' in data and expected in data
 finally:
  for p,s in before.items():p.write_text(s)
  clean()
worker=Path('app/src/dimension_edit.rs')
save=Path('app/src/save_hand.rs')
# Give only Save a distinct tag to switch off the ownership decision for
# that route alone. It already ends the ask itself, as on the old head.
run('r8-no-save',{
 save:save.read_text().replace('dimensions::ask::WorkerExit::Independent','dimensions::ask::WorkerExit::Blur(dimensions::ask::AskEnd::TakenBySave)'),
 worker:worker.read_text().replace('a.sketch == owner && self.ask_owns(field)','a.sketch == owner && self.ask_owns(field) && !matches!(exit, dimensions::ask::WorkerExit::Blur(dimensions::ask::AskEnd::TakenBySave))')
},'input::senders::bn_seven_save','wait disk was [(4, 44.0), (5, 16.0)], expected [(4, 44.0), (5, 2.0)]')
run('r8-sixth',{
 save:save.read_text()+'''
impl App {
    fn sixth_sender(&mut self, cx: &mut Cx, key: LiveId, id: ItemId, field: Field, shown: &str, exit: &FieldExit) -> bool {
        self.enter_field(cx, key, id, field, shown, exit, dimensions::ask::WorkerExit::Independent)
    }
}
'''
},'tests::sources::senders::every_dimension_sender','save_hand.rs sixth_sender calls enter_field')
