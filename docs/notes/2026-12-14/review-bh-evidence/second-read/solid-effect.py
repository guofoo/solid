from replay import *
def makefixture():
    d=json.loads((r/'windows/loss-trial-Undo-Line-ReturnKey/disk.solid').read_text())
    sk=d['items'][5]['sketch']
    sk['points'] += [dict(id=12,at=[-18.,37.]),dict(id=13,at=[-8.,32.])]
    sk['curves'].append(dict(id=10,number=10,type='line',a=12,b=13,drawing=True))
    sk['next_ids']=[14,11,8]
    return d
def change(way,redo):
    with window('body-'+way+'-'+str(redo),source=makefixture()) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        w.key('Escape')
        if redo:act(w,'Undo');opened(w)
        act(w,'Horizontal')
        act(w,'Redo' if redo else 'Undo')
        if way!='control':mouse(w,570,345)
        u=snap(w,'refused',True)
        say('REFUSED',way,redo,checking in u)
        snap(w,'opened',True,opened(w))
        if way=='same':mouse(w,570,345)
        else:mouse(w,653,386)
        snap(w,'next',True)
        w.key('Escape')
        act(w,'Finish Sketch')
        sk=save(w,'saved')
        say('WRITTEN',way,redo,sk['constraints'][7:],sk['points'][8:])
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'Extrude 3 volume')
        snap(w,'volume',True,u)
        say('BUILT',way,redo,re.findall('volume [0-9.]+ mm3',u))
for redo in [False,True]:
    for way in ['different','control','same']:
        try:change(way,redo)
        except Exception:traceback.print_exc()
