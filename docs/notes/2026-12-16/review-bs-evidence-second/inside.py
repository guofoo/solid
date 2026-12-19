from routes import *
src=R.parent.parent/'reviewBR/bh/windows/control-marked0/control.solid'
def ready(w):
    wait(w.nodes,lambda a:any(n.get('name')=='Pick a support edge or face' for n in a),'checked support')
def tryone(mode,tag):
    with W(tag+'-'+mode,src) as w:
        w.settled_tree();request(w,'Sketch 3');outcome(w);ready(w)
        if mode=='reopen':
            w.mouse('click',839,490,'time=50');w.dump('first')
            w.press('Finish Sketch');request(w,'Sketch 3');outcome(w);ready(w)
            w.mouse('click',839,490,'time=50.2');w.dump('one')
            w.mouse('click',839,490,'time=50.35');w.dump('two')
            return
        iskey=mode in ('ctrl','return')
        w.row('Length 1 = 12 mm');replace_field(w,'12','16' if iskey else '14');w.key('Escape')
        if mode=='redo':w.press('Undo');ready(w)
        if not iskey:
            w.press('Dimension');w.mouse('click',839,490,'time=50');w.dump('first')
        w.key('KeyZ','logo=1','shift='+str(int(mode=='redo')))
        if mode in ('far','redo'):w.mouse('click',490,221,'time=50.1')
        if iskey:
            click(w,839,490);click(w,839,490);replace_field(w,'12','14',False)
            if mode=='return':w.key('ReturnKey')
        w.dump('pending')
        if iskey:w.key('Escape')
        ready(w)
        if iskey:click(w,839,490)
        else:w.mouse('click',839,490,'time=50.2')
        w.dump('last')
        focus=next((n for n in w.nodes() if n['role']=='text_field' and 'focused' in n['states']),None)
        say('focus',mode,focus and focus.get('value'))
        w.text('18')
        w.dump('typed')
        if focus:assert next(n['value'] for n in w.nodes() if n['id']==focus['id'])=='18'
        w.key('ReturnKey');w.dump('made')
        w.key('Escape');w.press('Finish Sketch')
        doc=w.save_doc();w.row('Extrude 3');w.settled_tree()
        say('INSIDE',mode,sketch_of(doc,'Sketch 3')['constraints'][-2],[n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')])
for case in sys.argv[2:]:
    try:tryone(case,sys.argv[1])
    except Exception:traceback.print_exc()
