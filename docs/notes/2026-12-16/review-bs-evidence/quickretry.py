from recover import *
def run_trial(prefix,action,form):
    d=make('fillet')
    with W(prefix+'-'+action+'-'+form,d) as w:
        w.settled_tree();w.row('Extrude 1');replace_field(w,'20','22')
        enter(w,'toolbar','Sketch 3')
        say('first',w.bar())
        if action=='escape':w.key('Escape')
        elif action=='finish':
            if w.inside():w.press('Finish Sketch')
            else:w.key('Escape')
        elif action=='select':w.row('Sketch 1')
        elif action=='control':pass
        elif action=='repeat':w.press('Edit Sketch')
        w.dump('intervening')
        w.settled_tree()
        if action not in ('control','repeat'):
            w.dump('settled')
            if not w.inside():enter(w,'toolbar','Sketch 3')
        w.dump('second')
        outcome(w);w.dump('open')
        if not w.inside():return
        if prefix.startswith('main'):
            wait(w.nodes,lambda a:all(n.get('name')!='Checking support edges' for n in a),'inside check cleared')
        w.grab('pose')
        cols=[x for x in w.buttons() if 'mm (reference)' in x]
        say('EXPECTED LINE',cols,readout(w))
        if form=='diam':w.press('Dimension')
        x=692 if any('45 mm' in x for x in cols) else 825
        click(w,x,519);w.dump('point')
        if form=='diam':
            click(w,644,412);w.dump('axis');click(w,395,645)
        else:
            click(w,822,586);w.dump('line');w.press('Release Reference')
        w.dump('edit')
        w.press('Finish Sketch')
        doc=w.save_doc()
        s=sketch_of(doc,'Sketch 3')
        w.row('Extrude 3');w.settled_tree()
        def vol():return [n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')]
        say('RETRY',w.run.name,doc['items'][1]['extrude'],s['points'][1],s.get('part_curves'),s['constraints'][-1],vol())
        w.dump('built');w.grab('built')
if __name__=='__main__':
    for case in sys.argv[2:]:
        try:run_trial(sys.argv[1],*case.split('-'))
        except Exception:traceback.print_exc()
