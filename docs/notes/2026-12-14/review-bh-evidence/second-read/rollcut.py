from repair import *
def cut():
    d=joined()
    d['items'][5]['position'][2]=0.
    return d
def trial(label,route,offset):
    with window('cut-'+label+'-'+route,source=cut(),tag=label=='tag',binary=(r/'base/target/release' if label=='base' else None)) as w:
        pick(w,'Cut 2')
        u=wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'first cut exact')
        snap(w,'initial',True,u)
        if route=='checked':
            edit(w)
            final(w,'checkedfirst')
            act(w,'Finish Sketch')
            pick(w,'Cut 2')
        if route!='normal':
            act(w,'Roll Back')
            snap(w,'rolled')
        edit(w)
        if route=='normal':final(w,'current')
        else:w.settle()
        snap(w,'in',True)
        act(w,'Dimension')
        mouse(w,*offset)
        snap(w,'corner')
        mouse(w,650,300)
        snap(w,'placed',True)
        s=save(w,'save')
        say('VALUE',label,route,s['constraints'][-1])
        act(w,'Finish Sketch')
        if route!='normal':act(w,'Roll Forward',False)
        pick(w,'Cut 2')
        u=wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'edited cut exact')
        snap(w,'built',True,u)
        pick(w,'Extrude 3')
        snap(w,'extrude',False,w.settle())
        edit(w)
        final(w,'again')
        save(w,'resaved')
if __name__=='__main__':
    for label in sys.argv[1:]:
        for route,offset in [('rolled',(619,512)),('normal',(790,528)),('checked',(619,512))]:
            try:trial(label,route,offset)
            except Exception:traceback.print_exc()
