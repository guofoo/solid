from routes import *
for way in sys.argv[2:] or ways:
    d=data(TREE/'docs/notes/2026-12-06/by-hand-11/parts/cyl.solid')
    if way=='points':
        d['items']=d['items'][:3]
        hole(d,1,3,2)
    try:
        with W(sys.argv[1]+'-'+way,d) as w:
            wait(w.buttons,lambda b:'Cylinder 1' in b,'Cylinder 1')
            enter(w,way,'Sketch 1','Extrude 1')
            w.dump('ask');outcome(w);w.dump('open')
            assert w.inside()
            if way=='toolbar':w.grab('open')
            click(w,650,460)
            w.dump('click')
            assert w.inside()
            s=sketch_of(w.save_doc(),'Sketch 1')
            say('RIM',way,len(s['points']),s['points'][-1],s['support'])
    except Exception:traceback.print_exc()
