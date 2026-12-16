from point import *
from checkbar import snap
def traced(w,label):
    events=[x for x in w.sink.read_text().splitlines() if x.startswith('BS ')]
    say('JOBS',w.run.name,label,events[getattr(w,'at_event',0):])
    w.at_event=len(events)
def stock_doc(kind):
    d=make('fillet') if kind in ('recover','suppress','unsuppress','roll','forward','alternate') else data(GUIDE)
    pattern=kind=='pattern'
    if pattern or kind=='other':
        item=copy.deepcopy(d['items'][4])
        del item['combine']
        d['next_id']=9
        if pattern:
            item.update(id=8,name='Linear Pattern 1',suppressed=False,pattern=dict(source=5,whole_body=False,type='linear',axis='x',spacing=15.,count=2))
            for line in d['items'][-2]['sketch']['part_curves']:line[2]=8
            d['items'].insert(-2,item)
        else:
            item.update(id=8,name='Box 1',shape=dict(type='box',width=5.,height=5.,depth=5.),position=[15,3,1],visible=True)
            d['items'].append(item)
    return d
def stock(label,kind,action,build):
    d=stock_doc(kind)
    with W(label+'-'+kind+'-'+action,d,binary=build) as w:
        w.settled_tree();w.row('Sketch 3');traced(w,'ready')
        if kind in ('initial','return','retry'):
            if kind=='retry':w.key('KeyJ','k=down')
            w.press('Edit Sketch');snap(w,'first')
            if kind=='retry':w.key('Escape');w.key('KeyJ','k=up')
            else:outcome(w)
            w.settled_tree();snap(w,'ordinary');traced(w,'first')
            if kind=='initial':return
            if kind=='return':w.press('Finish Sketch');w.settled_tree()
            w.row('Sketch 3');traced(w,'between')
        else:
            if kind not in ('recover','alternate'):
                w.key('KeyJ','k=down');w.press('Edit Sketch');w.settled_tree();snap(w,'earlier')
                w.key('Escape');w.key('KeyJ','k=up');w.settled_tree();traced(w,'cancel')
            if kind in ('size','recover','alternate'):
                w.row('Extrude 1');replace_field(w,'20','22')
                if kind in ('recover','alternate'):
                    enter(w,'name' if kind=='alternate' else 'toolbar','Sketch 3');snap(w,'waiting')
                    w.key('Escape');snap(w,'escaped')
            elif kind=='rename':w.row('Sketch 1');replace_field(w,'Sketch 1','Base')
            elif kind=='other':w.row('Box 1');w.dump('box');replace_field(w,'5','7')
            elif kind=='selection':w.row('Sketch 1')
            elif kind in ('roll','forward'):
                w.row('Extrude 1');replace_field(w,'20','22');w.settled_tree();menu(w,'Cut 1','Roll Back');snap(w,'back')
                if kind=='forward':w.press('Roll Forward')
            elif kind in ('suppress','unsuppress'):
                menu(w,'Fillet 1','Suppress');snap(w,'off')
                if kind=='unsuppress':menu(w,'Fillet 1','Unsuppress')
            elif kind=='pattern':
                w.row('Linear Pattern 1');w.dump('pattern');replace_field(w,'2','3')
            snap(w,'action');w.settled_tree();traced(w,'change')
            if action in ('undo','redo'):
                w.press('Undo');w.settled_tree();snap(w,'undo');traced(w,'undo')
                if action=='redo':w.press('Redo');w.settled_tree();snap(w,'redo');traced(w,'redo')
            if kind!='alternate':w.row('Sketch 3')
            snap(w,'prior');traced(w,'row')
        if kind=='alternate':enter(w,'feature','Sketch 3')
        else:w.press('Edit Sketch')
        snap(w,'request');outcome(w);snap(w,'open');traced(w,'entry')
        if not w.inside():return
        say('LENGTH',w.run.name,[x for x in w.buttons() if 'reference' in x.lower()])
        w.grab('open')
        click(w,825,519);click(w,822,586)
        if 'Release Reference' not in w.buttons():w.dump('miss');w.grab('miss');raise AssertionError('no release')
        w.press('Release Reference');snap(w,'edit');w.press('Finish Sketch')
        result=w.save_doc();s=sketch_of(result,'Sketch 3')
        w.row('Extrude 3');w.settled_tree()
        volumes=[n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')]
        say('DISK',w.run.name,s['points'][1],s.get('part_curves'),volumes,result['items'][1]['extrude'],[(i['name'],i.get('suppressed'),i.get('pattern'),i.get('shape')) for i in result['items'] if i['id'] in (1,8)])
if __name__=='__main__':
    build=R/sys.argv[1]/'target/release' if sys.argv[1]!='tree' else B
    for probe in sys.argv[3:]:
        try:stock(sys.argv[2],*(probe.split('-') if '-' in probe else [probe,'plain']),build)
        except Exception:traceback.print_exc()
