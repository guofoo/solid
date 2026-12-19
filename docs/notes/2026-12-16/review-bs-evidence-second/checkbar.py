from side import *
def snap(w,label):
    nodes=w.nodes()
    bar=' | '.join(n.get('name') or n.get('text') or n.get('value') or '' for n in nodes if n['role']=='static_text' and (n.get('path','').endswith('.status') or n.get('path','').endswith('sketch_status')))
    mode='inside' if any(n.get('name')=='Finish Sketch' for n in nodes) else 'part'
    say('STATE',w.run.name,label,mode,bar)
    (w.run/(label+'.json')).write_text(json.dumps(nodes,ensure_ascii=False))
    return bar
def case(tag,op,width=1320):
    with W(tag,GUIDE,width=width) as w:
        begin(w);w.key('KeyJ','k=down')
        request(w,'Sketch 3')
        assert 'Checking support edges' in snap(w,'wait')
        if op=='save':
            w.rc('key','c=KeyS','logo=1','wait=0');w.rc('key','c=Escape','wait=1')
            snap(w,'escape');w.grab('escape')
        elif op in ('Measure','Fillet','Section','Move'):
            w.press(op);snap(w,'start')
        elif op=='selection':
            w.row('Sketch 1');snap(w,'selected')
        else:
            w.key('Escape','k=down');snap(w,'down')
            w.key('Escape','k=up');snap(w,'up')
        if op=='early':w.key('KeyW');snap(w,'early')
        w.key('KeyJ','k=up');w.settled_tree()
        if op=='save':wait(w.bar,lambda s:'Saving' not in s,'Save completion')
        b=snap(w,'settled')
        if op in ('save','selection','Measure','Fillet','Section','Move'):w.grab('last')
        if op=='save':
            say('SAVED',w.run.name,data(w.path)['items'][1]['extrude'])
            return 'Saved ' in b
        if op=='motion':
            w.mouse('move',290,180);snap(w,'pointer')
            w.mouse('move',*w.centre('button','Sketch 1'));snap(w,'row')
            w.mouse('move',*w.centre('button','Fit'));snap(w,'button')
            w.mouse('move',290,180);snap(w,'back')
            w.mouse('scroll',350,350,'dy=80');snap(w,'wheel')
        if op=='blank':click(w,300,190);snap(w,'empty')
        if op=='noop':w.key('KeyW');snap(w,'key')
        if op in ('undo','redo'):
            if op=='undo':w.key('KeyZ','logo=1')
            else:w.key('KeyZ','logo=1','shift=1')
            snap(w,op);w.settled_tree();snap(w,'later')
            say('H',op,w.save_doc()['items'][1]['extrude'])
        if op in ('again','again-select'):
            w.key('KeyJ','k=down');request(w,'Sketch 3');snap(w,'again')
            if op=='again':w.key('Escape')
            else:w.row('Sketch 1')
            snap(w,'twice');w.key('KeyJ','k=up');w.settled_tree();snap(w,'late')
        if op in ('Measure','Fillet','Section','Move'):
            w.mouse('move',650,467);snap(w,'hover');w.mouse('move',280,182);snap(w,'leave')
        return True
if __name__=='__main__':
    for op in sys.argv[2:]:
        try:
            if op.isdigit():
                for i in range(1,7):
                    if case(sys.argv[1]+op+'-'+str(i),'save',int(op)):break
            elif op.startswith('long'):
                for i in range(1,7):
                    if case(sys.argv[1]+op+'-'+str(i)+' '+'machined surface finish inspection '*5,'save',int(op[4:])):break
            else:case(sys.argv[1]+'-'+op,op)
        except Exception:traceback.print_exc()
