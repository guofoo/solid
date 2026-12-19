from routes import *
from replay import clicks
commands='Select|Move|Rotate|Measure|Fillet|Chamfer|Shell|Sketch on Face|Hole|Rib|Extrude Cut|Revolve|Revolve Cut|Sweep|Loft|Linear Pattern|Circular Pattern|Mirror|Plane|Extrude|Section|Roll Back|Fit|Save|Edit Sketch|Duplicate|Box|Cylinder|Sphere|Cone|Torus|Sketch Front|Sketch Top|Sketch Right|Union|Cut|Intersect|Front|Back|Top|Bottom|Right|Left|Iso|Perspective|Shaded Edges|Shaded|Wireframe'.split('|')
extra='layers|menuFirst|question|digits|undo|redo|return|another|sketch|face|hide|orbit|cmdsave|long|ready|rebuild|otherEdit|word|digitsFocus'.split('|')
pairs='three|drag|key|undoBetween|rename|rebuildBetween|shiftFirst|shiftLast|cmdFirst|cmdLast|label|background|button|wrap'.split('|')
def begin(w):
    w.settled_tree()
    w.row('Extrude 1');replace_field(w,'20','22')
def pair(w,case):
    begin(w)
    x,y=w.centre('button','Sketch 3')
    if case=='label':
        request(w,'Sketch 3');outcome(w)
        x,y=831,490
    if case=='background':x,y=320,175
    if case=='button':x,y=w.centre('button','Fit')
    def single(t,mods=[]):
        w.mouse('move',x,y);w.mouse('down',x,y,f'time={t}',*mods);w.mouse('up',x,y,f'time={t+.05}',*mods)
    single(1000,{'shiftFirst':['shift=1'],'cmdFirst':['logo=1']}.get(case,[]))
    w.dump('one')
    if case=='key':w.key('KeyW')
    if case=='undoBetween':w.key('KeyZ','logo=1')
    if case=='rebuildBetween':w.key('KeyB','logo=1')
    if case=='rename':replace_field(w,'Sketch 3','Renamed')
    if case=='drag':
        w.mouse('down',x,y,'time=1000.08');w.mouse('move',x,y+66,'time=1000.10');w.mouse('up',x,y+66,'time=1000.13')
    if case=='label':
        w.press('Finish Sketch');request(w,'Sketch 3');outcome(w)
    if case=='wrap':w.press('Edit Sketch');outcome(w)
    w.dump('between')
    single(1000.2,{'shiftLast':['shift=1'],'cmdLast':['logo=1']}.get(case,[]))
    w.dump('two')
    if case in ('three','key','label','wrap'):
        single(1000.35);w.dump('three')
    outcome(w);w.dump('result')
def trial(case,tag):
    src=data(GUIDE)
    name='Sketch 3'
    if case=='long':
        name='Bracket support sketch for the very long mounting flange'
        src['items'][5]['name']=name
    with W(tag+'-'+case,src,width=483 if case=='long' else 760 if case=='wrap' else 1320) as w:
        if case in pairs:
            pair(w,case);return
        begin(w)
        if case=='redo':w.press('Undo')
        w.key('KeyJ','k=down')
        request(w,name);b=w.dump('wait')
        assert 'Checking support edges' in b
        if case in commands:w.press(case)
        elif case in ('layers','menuFirst','return','digitsFocus','word'):
            if case=='menuFirst':menu(w,name,None)
            if case=='word':
                n=next(n for n in w.nodes() if n['role']=='text_field' and n.get('value')==name)
                x,y,a,h=n['bounds'];w.mouse('dblclick',round(x+20),round(y+h/2));w.text('Plate')
                w.dump('typed');w.key('Escape')
            else:
                replace_field(w,name,'Sketch 3b',case=='return')
                if case=='layers':menu(w,name,None)
                if case in ('layers','menuFirst'):
                    w.dump('stack')
                    for i in range(3):
                        w.key('Escape');w.dump('esc'+str(i))
                if case=='digitsFocus':
                    w.text('4');w.dump('typed')
        elif case=='question':menu(w,name,'Delete');w.dump('question');w.key('Escape')
        elif case=='digits':
            w.text('3');w.key('Key4','k=down');w.dump('held')
        elif case=='undo':w.press('Undo')
        elif case=='redo':w.press('Redo')
        elif case=='another':w.row('Extrude 1')
        elif case=='sketch':w.row('Sketch 1')
        elif case=='face':click(w,700,450)
        elif case=='orbit':
            w.mouse('move',700,450);w.mouse('down',700,450)
            for i in [1,2,3]:w.mouse('move',700+15*i,450)
            w.mouse('up',745,450)
        elif case=='cmdsave':w.key('KeyS','logo=1')
        elif case=='ready':
            wait(lambda:readout(w),lambda a:a and 'updating' not in a[0],'ready sketch')
            w.key('Escape')
        elif case=='long':w.grab('waiting');w.press('Fillet');w.grab('ended')
        elif case=='hide':
            n=next(n for n in w.nodes() if n['role']=='check_box')
            w.rc('ui','act','node='+n['id'],'toggle','wait=1')
        elif case=='rebuild':w.key('KeyB','logo=1')
        elif case=='otherEdit':menu(w,'Sketch 1','Edit Sketch')
        w.dump('after')
        w.key('KeyJ','k=up')
        if case=='digits':
            w.dump('held4');w.key('Key4','k=up');outcome(w);w.text('7')
        if case=='digitsFocus':w.dump('focused');w.text('7');w.dump('later');w.key('ReturnKey')
        if case in ('Fit','Save','Edit Sketch','cmdsave','orbit','Select','question'):outcome(w)
        w.dump('result')
        if case in ('return','undo','redo','hide','digitsFocus','Save','cmdsave','word','layers','menuFirst','digits','ready','otherEdit'):
            if case not in ['Save','cmdsave']:doc=w.save_doc()
            else:
                wait(w.bar,lambda b:'Saving' not in b,'file operation');doc=data(w.path)
            say('SAVED',case,doc['items'][1]['extrude'],doc['items'][4]['visible'],doc['items'][5]['name'])
if __name__=='__main__':
    for task in sys.argv[2:]:
        for case in {'commands':commands,'extra':extra,'pairs':pairs}.get(task,[task]):
            try:trial(case,sys.argv[1])
            except Exception:traceback.print_exc()
