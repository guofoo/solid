from design import *
def select_recent(w,path):
    if not any(path.name in m for m in re.findall(r'(?:button|menu_item) "([^"]*)"',w.ui())):w.press('Recent')
    def found():
        return re.search(r'#([0-9a-f]+) (?:button|menu_item) "[^"]*'+re.escape(path.name)+r'[^"]*"',w.ui())
    m=w.until('recent name '+path.name,found);w.rc('ui','act',f'node={m[1]}','press','wait=1')
def run(tool,field):
    t='dirtyrecent-'+tool.replace(' ','')+('-draft' if field else '-edit')
    b=fixture(t+'-b',[box(1,'Saved elsewhere'),box(2,'Second survivor',at=(60,10,0))])
    a=open_stage(t,'block')
    with opened(b,t+'-teach') as w:pass
    with opened(a,t) as w:
        if field:
            row(w,'Linear Pattern 1');idx=next(i for i,(_,v) in enumerate(fields(w.ui())) if v=='4');typ(w,idx,'5')
            print('DRAFT',t,fields(w.ui())[:4],w.title())
        else:
            w.press('Sphere');expect_row(w,'Sphere 1');w.key('Escape');w.press(tool)
            if tool!='Plane':row(w,'Hole 3')
        before_title=w.title();select_recent(w,b)
        def decision():
            st=w.status() or ''
            return 'opened' if b.name in w.title() else ('warned' if any(i in st.lower() for i in ('unsaved','discard','again to')) else None)
        which=w.until('opened or warned about unsaved work',decision);print('RECENT',t,before_title,which,w.title(),w.status())
        if which=='warned':
            w.key('Escape');saved(w);select_recent(w,b);w.until('recent file opened after saving',lambda:b.name in w.title())
        w.path=b;w.press('Delete');print('DELETE',t,w.status());saved(w)
        ad=json.loads(a.read_text());print('SOURCE',t,[(i['name'],i.get('pattern',{}).get('count')) for i in ad['items'][-3:]])
if __name__=='__main__':
    for tool in ('Plane','Linear Pattern','Circular Pattern','Mirror'):wrap(run,tool,False)
    wrap(run,'Linear Pattern',True)

