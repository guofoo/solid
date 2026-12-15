from fixtures import *
def sizecase(kind,build,delay,suffix=''):
    fixed=kind=='equal'
    doc=base('marked',0) if fixed else fixture('W',kind).doc
    name='checked-width-'+kind+'-'+build+'-'+str(delay)+suffix
    with window(name,source=doc,binary=r/'main/target/release' if build=='main' else None) as w:
        row='Sketch 3' if fixed else 'Sketch 2'
        edit(w,row)
        if delay:
            if build=='main':opened(w)
            else:opened(w)
        x,y={'converted':(478,548),'on':(478,461),'along':(586,548),'equal':(480,528)}[kind]
        mouse(w,x,y,delay=0)
        t=snap(w,'entry',True)
        say('PICK',name,state(t),status(t),[(n['path'].split('.')[-1],n['value']) for n in w.full if n['role']=='text_field'])
        if build=='main':u=opened(w)
        else:u=opened(w)
        snap(w,'open',True,u)
        if 'Width' not in u:
            say('MISS',name)
            return
        w.change('100' if fixed else '40','50' if fixed else '60','param2')
        t=snap(w,'answer',True)
        act(w,'Save')
        u=wait(w.ui,lambda t:'Saving ...' not in t,'saved document')
        assert 'Saved' in u,status(u)
        shutil.copyfile(w.path,w.run/'disk.solid')
        item=json.loads(w.path.read_text())['items'][5 if fixed else 2]['sketch']
        say('RESULT',name,item['points'][:4],len(item['constraints']),status(t),digest(w.path))
if __name__=='__main__':
    for build in sys.argv[1:]:
        for kind in ('converted','on','along','equal'):
            for delay in (False,True):
                try:sizecase(kind,build,delay)
                except Exception:traceback.print_exc()
