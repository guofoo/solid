from replay import *
def missing():
    d=doc('marked')
    s=d['items'][0]['sketch']
    s['next_ids'][1]=6
    s['curves'][0]['id']=5
    s['constraints'][0]['curve']=5
    s['outlines'][0]['curves'][0]=5
    return d
def joined():
    d=doc('marked')
    d['items'][5]['position'][2]=15.
    d['items'][6]['position'][2]=15.
    d['next_id']=9
    row=copy.deepcopy(d['items'][4])
    row.update(id=8,name='Cut 2',combine=dict(mode='cut',inputs=[5,7]))
    d['items'].append(row)
    return d
def broken():
    d=doc('marked')
    d['items'][4]['combine']['mode']='intersect'
    d['items'][3]['position'][0]=300.
    return d
def final(w,label):
    return snap(w,label,True,wait(w.ui,lambda u:'Length 2 = updating' not in u and 'Checking support edges"' not in u and settled(u),'finished check or no editor'))
def run(c):
    source=joined() if 'joined' in c else missing() if c.startswith('miss') else broken() if c=='broken' else gonepart(False) if c.startswith('cyl') else base('marked',0)
    with window('repair-'+c,source=source) as w:
        if c.startswith('del'):
            pick(w,'Extrude '+c[-1])
            act(w,'Delete')
            act(w,'Delete '+('2' if c[-1]=='3' else '7'))
            snap(w,'removed')
            act(w,'Undo')
            snap(w,'undo')
            edit(w)
            snap(w,'entered')
            final(w,'answer')
            act(w,'Finish Sketch')
            save(w,'restored')
        elif 'roll' in c:
            w.settle()
            pick(w,'Cut '+c[-1])
            act(w,'Roll Back')
            u=snap(w,'rolled',True)
            say(rows(u)[-15:])
            pick(w,'Sketch 3')
            snap(w,'picked')
            act(w,'Edit Sketch',False)
            u=snap(w,'entered',True)
            if 'Finish Sketch' in u:
                act(w,'Fix')
                snap(w,'refused')
                final(w,'answer')
                act(w,'Finish Sketch')
            act(w,'Roll Forward',False)
            edit(w)
            final(w,'forward')
        elif c=='duplicate':
            w.settle()
            pick(w,'Sketch 3')
            act(w,'Duplicate')
            u=snap(w,'duplicate')
            say(rows(u)[-18:])
            act(w,'Edit Sketch',False)
            snap(w,'entered')
            act(w,'Undo')
            snap(w,'undo')
            act(w,'Finish Sketch',False)
            act(w,'Undo')
            snap(w,'back')
            act(w,'Redo')
            snap(w,'again')
            act(w,'Edit Sketch',False)
            final(w,'answer')
        else:
            edit(w)
            snap(w,'before')
            final(w,'ready')
            mouse(w,822,615)
            snap(w,'picked',True)
            cmd={'del':'Delete','rep':'Replace Reference'}.get(c[-3:],'Release Reference')
            act(w,cmd)
            snap(w,'action',True)
            if cmd=='Replace Reference':
                mouse(w,880,615)
                snap(w,'replace',True)
            final(w,'final')
            s=save(w,'saved')
            say('ITEM',c,s.get('part_curves'),s['constraints'][-1])
            act(w,'Finish Sketch')
            snap(w,'finish',True,w.settle())
if __name__=='__main__':
    for c in sys.argv[1:]:
        try:run(c)
        except Exception:traceback.print_exc()
