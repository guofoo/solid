import os,sys
from pathlib import Path
p=Path(os.environ['O'])/'probes2'
base=(p/'real_window.py').read_text().split('arg=os.environ')[0]
exec(compile(base,'controls','exec'))
def field_question():
    tool=item(2,'Box 2',position=(0,10,0),shape=dict(type='box',width=10.,height=10.,depth=40.))
    cut=item(3,'Cut 1',combine=dict(mode='cut',inputs=[1,2]))
    with opened('question-field',(block,tool,cut)) as w:
        w.select('Box 1');w.volume(24000)
        print('FIELDS',w.rc('ui','find','role=text_field'),flush=True)
        w.field(1,'47')
        print('UI typed',w.rc('ui','find','role=text_field'),flush=True)
        w.press('Delete');print('AFTER Delete',summary(w),flush=True)
        w.press('Cancel');saved=w.save();print('AFTER Cancel',[(i['name'],i.get('shape'))for i in saved['items']],flush=True)
        w.select('Box 1');w.press('Delete');w.key('Escape');print('ESC',summary(w),flush=True)
        w.press('Delete');w.press('Sphere');w.expect('Sphere 1');saved=w.save();print('OTHER',[(i['name'],i.get('shape')) for i in saved['items']],flush=True)
def long_window():
    items=[block]
    for i in range(2,201):
        f=item(i,'Round '+str(i-1),fillet=dict(source=i-1,radius=1.,edges=[[0.,10.,15.]]));f['suppressed']=True;items.append(f)
    with opened('question-200',items) as w:
        w.select('Box 1');w.press('Delete');w.expect('Delete 200')
        tree=w.ui();print('LONG', [l.strip() for l in tree.splitlines() if 'more, marked' in l],flush=True)
        print('LONG accessible rounds',sum('button "Round ' in l for l in tree.splitlines()),flush=True)
        for view in ('Fit','Top','Front','Iso'):
            w.press(view);w.expect('Delete 200');print('LONG view accepted',view,flush=True)
        w.press('Cancel');print('LONG cancel',summary(w),flush=True)
def suppressed():
    f=item(2,'Fillet 1',fillet=dict(source=1,radius=2.,edges=[[0.,10.,15.]]));f['suppressed']=True
    with opened('edge-suppressed',(block,f)) as w:
        w.press('Iso');tree=w.ui();print('ROWS', [l.strip() for l in tree.splitlines() if 'Fillet 1' in l],flush=True)
        name=re.search(r'button "(Fillet 1[^"]*)"',tree).group(1);w.press(name);w.expect('button "Edges"')
        w.press('Edges');print('SUPPRESSED edit',summary(w),flush=True);w.click(w.at(128,-176));print('SUPPRESSED click',summary(w),flush=True)
        w.press('Finish');print('SUPPRESSED after',summary(w),flush=True);w.press('Cancel Edges') if 'button "Cancel Edges"' in w.ui() else None
def delete_active():
    f=fillet
    with opened('question-running',(block,f)) as w:
        w.select('Box 1');w.volume(24000);w.press('Rebuild') if 'button "Rebuild"' in w.ui() else w.rc('key','c=KeyB','ctrl=1','wait=1')
        w.press('Delete');print('RUNNING prompt',summary(w),flush=True);w.press('Cancel')
def onevisit():
    with opened('edges-onevisit',(block,fillet)) as w:
        w.press('Iso');w.select('Fillet 1');w.volume(24000-ROUND);w.press('Edges');w.expect('Picked: 1 edge')
        w.click(w.at(128,-176));w.expect('2 edges');w.click(w.at(-130,-25));w.expect('Took away')
        w.press('Finish');w.expect('now has 1 edge');w.volume(24000-ROUND)
        saved=w.save();print('ONE VISIT',saved['items'][-1]['fillet'],flush=True)
        w.press('Undo');w.press('Redo');saved=w.save();print('REDO',saved['items'][-1]['fillet'],flush=True)
def run():
    {'field':field_question,'long':long_window,'suppressed':suppressed,'running':delete_active,'onevisit':onevisit}[os.environ['CASE']]()
run()

