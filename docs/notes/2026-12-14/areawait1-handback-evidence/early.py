from ui import *
def exercise(tag,part,action):
    folder=r/'windows'/tag
    folder.mkdir(parents=True)
    path=folder/'part.solid'
    shutil.copyfile(r/'parts'/(part+'.solid'),path)
    w=W(path,folder)
    try:
        wait(lambda:w.sink.read_text(),lambda u:"[makepad-remote] pid="+str(w.p.pid)+" " in u,"own pid")
        wait(w.ui,lambda u:"Extrude 3" in rows(u),"Extrude 3 row")
        return action(w)
    finally:
        w.quit()
def capture(w,label,frame=False):
    u=w.ui()
    (w.run/(label+'.txt')).write_text(u)
    if frame: w.rc('grab','out='+str(w.run/(label+'.png')))
    return u
def figures(u):
    return re.findall(r'closed outline, area (.*?) mm2|(?:static_text ")(updating\.\.\.)',u)
def watch(w,part,trace):
    target='660' if part=='bothsplit' else '1200'
    def select_body():
        assert "handled:" in w.rc("ui","act",'q=role=button name="Extrude 3"',"press","wait=0")
        return wait(w.ui,lambda u:'volume '+str(3*int(target))+' mm3' in u,'Extrude 3 exact volume '+str(3*int(target)))
    body=select_body()
    (w.run/"solid.txt").write_text(body)
    sketch=next(n for n in rows(body) if n.startswith("Sketch 3"))
    print(w.rc("ui","act",f'q=role=button name="{sketch}"',"press","wait=0"))
    samples=[]
    for k in range(32):
        label='sample%02d'%k
        u=capture(w,label)
        val=figures(u)
        if not k or samples[-1]!=val or k==31:
            w.rc('grab','out='+str(w.run/(label+'.png')))
            print('OBS',date(),k,val,flush=True)
        samples.append(val)
    if not trace:
        for k in range(5):
            select_body()
            w.row('Sketch 3')
            samples.append(figures(capture(w,'back'+str(k),k==4)))
        print('BACK',samples[32:],flush=True)
        assert samples[31:]==[[(target,'')]]*6,samples
        assert all(v in ([('','updating...')],[(target,'')]) for v in samples), samples
    return samples
if __name__=='__main__':
    trace=sys.argv[1].startswith("trace")
    for i in range(3):
        for part in ('mixed','bothlong','bothsplit'):
            name=sys.argv[1]+str(i)+'-'+part
            values=exercise(name,part,lambda w:watch(w,part,trace))
            print(name,values,flush=True)
