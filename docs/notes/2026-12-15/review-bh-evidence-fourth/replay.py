from bh import *
def start(w,k):
    if k:
        w.settle()
        edit(w,'Sketch 1')
        mouse(w,701,615)
        w.change('45','100')
        act(w,'Finish Sketch')
        if k==2:
            act(w,'Undo')
            act(w,'Redo')
def base(part,k):return r/'windows'/('control-'+part+str(k))/'control.solid'
def one(part,k,case,tag=False,pre=''):
    label=pre+('tag-' if tag else '')+case+'-'+part+str(k)
    reference=base(part,k)
    with window(label,part,tag,width(part,45) if k else (base(part,0) if case!='control' else None)) as w:
        start(w,k)
        if case=='control':
            save(w,'control')
            return
        edit(w)
        pt=(619,527 if k else 528)
        if case=='label':act(w,'Length 2 = updating... (reference)')
        if case=='point':mouse(w,*pt)
        if case=='line':mouse(w,480,pt[1])
        if case=='release':
            mouse(w,733,613)
            act(w,'Release Reference')
        if case in ('dist','dia'):
            act(w,'Dimension')
            mouse(w,*pt)
            if tag:
                if case=='dia':
                    mouse(w,561,580)
                    mouse(w,479,680)
                else:mouse(w,650,300)
        u=snap(w,'early',True)
        if not tag:
            assert state(u)=='checking',state(u)
            if case in ('dist','dia','release'):
                say('REFUSAL',checking in u)
                save(w,'refused')
                say('BYTE',label,digest(w.path),digest(reference),w.path.read_bytes()==reference.read_bytes())
            u=snap(w,'after',True,opened(w))
            if case=='dist':
                mouse(w,789 if k else 791,pt[1])
                mouse(w,650,300)
            if case=='dia':
                mouse(w,781 if k else 783,525)
                mouse(w,556,580)
                mouse(w,479,680)
            if case=='release':act(w,'Release Reference')
        if case not in ('dist','dia','release'):return
        snap(w,'taken',True)
        s=save(w,'result')
        say('RESULT',label,s['constraints'][-1],s['points'][1],s.get('part_curves'))
        if case=='release':
            act(w,'Finish Sketch')
            pick(w,'Extrude 3')
            u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final Extrude 3')
            snap(w,'built',True,u)
def run(*args):
    try:one(*args)
    except Exception:traceback.print_exc()
if __name__=='__main__':
    for part in ('marked','mixed','guide'):
        for k in range(3):
            run(part,k,'control')
            for case in {'marked':['label','line','point','dist','release'],'mixed':['line','point','dist','release'],'guide':['dia']}[part]:
                run(part,k,case)
    for case in ('dist','dia','release'):run('guide' if case=='dia' else 'marked',0,case,True)
