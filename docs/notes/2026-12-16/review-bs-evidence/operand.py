from side import *
for tool in sys.argv[2:]:
    try:
        doc=data(GUIDE);doc['items'].pop()
        with W(sys.argv[1]+'-'+tool,doc) as w:
            begin(w)
            w.key('KeyJ','k=down')
            request(w,'Sketch 3');w.dump('wait')
            w.press(tool);w.dump('after');w.key('KeyJ','k=up')
            w.settled_tree()
            w.dump('released')
            if 'Checking support edges for' in w.bar() and not any('focused' in f[-1] for f in w.fields()):
                w.key('Escape');w.dump('esc')
            w.dump('result')
            if tool in ('Extrude','Extrude Cut','Revolve','Revolve Cut','Rib','Hole'):
                if not w.inside() and not any('focused' in f[-1] for f in w.fields()):
                    w.press('Save');w.dump('save')
                    if 'Saving' in w.bar(): wait(w.bar,lambda b:'Saving' not in b,'save operation')
                    say('FILE',tool,[i['name'] for i in data(w.path)['items']])
    except Exception:traceback.print_exc()
