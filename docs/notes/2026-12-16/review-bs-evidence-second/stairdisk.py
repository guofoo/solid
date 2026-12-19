from side import *
def run_case(tag,case):
    with W(tag+'-'+case,STAIR,width=int(case)) as w:
        w.settled_tree()
        pass
        request(w,'Sketch 4')
        def snap(label):
            nodes=w.nodes()
            bar=' | '.join(n.get('name') or n.get('text') or n.get('value') or '' for n in nodes if n['role']=='static_text' and (n.get('path','').endswith('.status') or n.get('path','').endswith('sketch_status')))
            mode='inside' if any(n.get('name')=='Finish Sketch' for n in nodes) else 'part'
            say('STATE',case,label,mode,bar)
            (w.run/(label+'.json')).write_text(json.dumps(nodes,ensure_ascii=False))
            return bar
        snap('request')
        if case.startswith('slow'):
            w.key('KeyS','logo=1')
            wait(w.bar,lambda b:'Saved ' in b,'Save receipt')
            snap('completed')
        else:w.rc('key','c=KeyS','logo=1','wait=0')
        if not case.startswith('noesc'):w.rc('key','c=Escape','wait=1')
        snap('after');w.grab('after')
        pass
        w.settled_tree()
        if case.startswith('noesc'):outcome(w)
        if not w.inside():wait(lambda:readout(w),lambda a:a and 'updating' not in a[0],'final Sketch 4 readout')
        snap('final');w.grab('final')
        say('SAVED',case,data(w.path)['items'][1]['extrude'])
for case in sys.argv[2:]:
    try:run_case(sys.argv[1],case)
    except Exception:traceback.print_exc()
