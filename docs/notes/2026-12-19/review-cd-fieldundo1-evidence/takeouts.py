from pathlib import Path
import subprocess as sp,os,re,sys
root=Path(os.environ['D']); os.chdir(root/'tree')
p=Path('app/src/panel_text.rs')
s=(Path(os.environ['R'])/p).read_text()
def run(tag,*filters):
 def now():return int(sp.check_output(['/bin/date','+%s']))
 t=now()
 with (root/(tag+'.log')).open('w') as f:
    code=sp.call(['cargo','test','--release','--offline','-p','solid','--',*filters,'--nocapture'],stderr=sp.STDOUT,stdout=f)
 msg=f'{tag} exit {code} seconds {now()-t}'
 print(msg,flush=True)
 with (root/'timing').open('a') as f:print(msg,file=f)
guard='every_text_field_is_published_or_in_the_door_list'
if __name__=='__main__':
 try:
    for tag,value,filters in [
        ('exit',s.replace('break_history(cx, &self.ui.text_input(cx, &[key]));',''),['law_u_an_exit_with_the_focus_staying']),
        ('start',s.replace('if !value.edited.get() { break_history(cx, &input); }',''),['law_u_across_visits']),
        ('binding',s.replace('if rebound || input.text()', 'if input.text()'),['law_u_across_rows','law_u_meaning_changes_under_the_focus']),
        ('unheld',re.sub(r'\[LiveId; 15\] = \[.*?\];','[LiveId; 0] = [];',s,flags=re.S),['visits::unheld::',guard]),
        ('omission',s.replace('[LiveId; 15]','[LiveId; 14]').replace('    live_id!(feature_pick_value), live_id!(feature_pick_count),','    live_id!(feature_pick_value),'),['law_u_g_across_visits',guard]),
        ('refused',s.replace('if !value.edited.get() { break_history(cx, &input); }','break_history(cx, &input);'),['a_refused_draft_keeps_its_own_undo'])]:
        assert value!=s
        p.write_text(value)
        run(tag,*filters)
 finally:p.write_text(s)
