from side import *
def go(tag,case):
    d=data(GUIDE)
    if case=='hole':d=hole(d,5,7,6)
    with W(tag+'-'+case,d) as w:
        begin(w)
        if case=='rename':
            pair(w,'rename');return
        if case.startswith('label'):
            request(w,'Sketch 3');outcome(w)
            wait(w.nodes,lambda a:any(n.get('name')=='Pick a support edge or face' for n in a),'checked support')
            if case=='labelchange':
                w.press('Line');w.mouse('click',831,490,'time=50.00');w.key('Escape');w.key('Escape')
            w.dump('pre');w.grab('pre')
            for j in range(2):
                w.mouse('click',831,490,'time='+str(50.15+j*.15));w.dump('tap'+str(j))
                say('FOCUSED',[f for f in w.fields() if 'focused' in f[-1]])
            return
        w.key('KeyJ','k=down')
        enter(w,'points' if case=='hole' else 'toolbar','Sketch 3')
        w.dump('request')
        if case=='hole':w.press('Edit Sketch')
        if case=='other':menu(w,'Sketch 1','Edit Sketch')
        if case=='value':
            w.press('Fillet');replace_field(w,'2','12',False);w.dump('field');w.key('Escape')
        if case=='save':
            w.rc('key','c=KeyS','logo=1','wait=0');w.rc('key','c=Escape','wait=1')
        if case=='focusready':
            replace_field(w,'Sketch 3','Sketch 3b',False)
            w.key('KeyJ','k=up');w.dump('draft');w.key('Escape')
        if case=='slowother':
            menu(w,'Sketch 1','Edit Sketch')
        w.dump('after');w.key('KeyJ','k=up');w.settled_tree();w.dump('result')
        if case=='hole':
            click(w,395,621);w.dump('firstClick');s=sketch_of(w.save_doc(),'Sketch 3');say('HOLE',s['points'][-1])
for case in sys.argv[2:]:
    try:go(sys.argv[1],case)
    except Exception:traceback.print_exc()
