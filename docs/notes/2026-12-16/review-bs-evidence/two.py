from routes import *
def make(label):
    d=data(GUIDE)
    parts=d['items']
    last=5
    def feature(number,feature,value):
        nonlocal last
        new=copy.deepcopy(parts[4]);del new['combine']
        new.update(id=number,name=feature,suppressed=False)
        new.update(value)
        parts.insert(-2,new)
        last=number
        d['next_id']=number+1
    if label in ['fillet','named','suppress','roll','both','double','cancel']:
        feature(8,'Fillet 1',{'fillet':{'source':5,'radius':200.,'edges':[[50,0,20]] if label=='named' else []}})
    if label in ('chamfer','double','both'):
        feature(last+1 if last==8 else 8,'Chamfer 1',{'chamfer':{'source':last,'size':200. if label!='both' else 1.,'edges':[]}})
    if label=='shell':
        feature(8,'Shell 1',{'shell':{'source':5,'thickness':200.,'open':{'point':[20,0,20],'normal':[0,0,1]}}})
    if label=='hole':
        feature(8,'Hole 1',{'hole':{'source':5,'diameter':3.,'depth':None,'at':{'point':[150,0,20],'normal':[0,0,1]}}})
    if label=='cut':
        feature(8,'Box 1',{'shape':{'type':'box','width':30.,'height':40.,'depth':20.}})
        parts[-3]['position']=[200,0,0];parts[-3].pop('suppressed')
        feature(9,'Cut 2',{'combine':{'mode':'cut','inputs':[5,8]}})
    for row in parts[-2]['sketch']['part_curves']:row[2]=last
    return d
def trial(label,stage,tag):
    d=make(label)
    with W(tag+'-'+label+'-'+stage,d) as w:
        wait(w.buttons,lambda a:any(n and n.startswith('Sketch 3') for n in a) or 'Dismiss' in a,'Sketch 3 present')
        if stage=='after':
            w.settled_tree()
            w.row('Fillet 1' if label in ('fillet','named','double','both','suppress','roll','cancel') else {'cut':'Cut 2','hole':'Hole 1','shell':'Shell 1','chamfer':'Chamfer 1'}[label])
            w.dump('stock')
            say('STOCK', [x for x in w.buttons() if 'failed' in str(x)], [n.get('name') for n in w.nodes() if n['role']=='static_text' and ('failed' in (n.get('name') or '').lower() or 'volume' in (n.get('name') or ''))])
        if label=='double':
            w.row('Chamfer 1');w.dump('pair');replace_field(w,'200','1')
            w.dump('smaller')
        if label=='suppress':
            for action in ['Suppress','Unsuppress']:
                menu(w,'Fillet 1',action);w.dump(action)
        if label=='roll':
            menu(w,'Cut 1','Roll Back');w.dump('rolled')
            w.press('Roll Forward');w.dump('forward')
        if stage=='during':
            w.row('Extrude 1');replace_field(w,'20','22')
        if stage=='before':
            x,y=w.centre('button','Sketch 3');w.mouse('dblclick',x,y)
        else:
            enter(w,'toolbar','Sketch 3')
        if label=='cancel':
            w.key('Escape');w.dump('cancel');w.settled_tree();w.press('Edit Sketch')
        b=w.dump('asked')
        if not w.inside() and 'Checking support' not in b:raise AssertionError(b)
        outcome(w);w.dump('open');say('READOUT',readout(w),[x for x in w.buttons() if 'reference' in x.lower()])
        if not w.inside():return
        w.grab('open')
        click(w,692 if any('45 mm (reference)' in v for v in w.buttons()) else 825,519);w.dump('point2');click(w,822,586);w.dump('picked')
        if 'Release Reference' not in w.buttons():
            click(w,822,586);w.dump('picked2')
        if 'Release Reference' in w.buttons():
            w.press('Release Reference');w.dump('release')
        w.press('Finish Sketch')
        doc=w.save_doc()
        s=sketch_of(doc,'Sketch 3')
        say('RECOVERY',w.run.name,s['points'][1],s.get('part_curves'),s['constraints'][-1],'equal sketch',s==sketch_of(d,'Sketch 3'))
        w.row('Extrude 3');w.settled_tree()
        say('BUILT',w.run.name,[n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')])
if __name__=='__main__':
    for case in sys.argv[2:]:
        try:trial(*case.split('-'),sys.argv[1])
        except Exception:traceback.print_exc()
