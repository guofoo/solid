from draft_exits import *
def run():
    t='count-shortcut-recheck';g=base()+[pattern()];p=fixture(t,g)
    with opened(p,t) as w:
        show(w,'Linear Pattern 1');print('SELECT',w.status())
        before=p.stat().st_mtime_ns;data=p.read_bytes();typ(w,3,'5');w.key('KeyS','logo=1')
        # Reading the focused field and state crosses the remote event boundary without a sleep.
        u=w.ui();value=fields(u)[3][1];print('SHORTCUT','field',value,'mtime unchanged',p.stat().st_mtime_ns==before,'bytes unchanged',p.read_bytes()==data,'status',w.status())
        m=re.search(r'button "Save" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)',w.ui());x,y,ww,hh=map(int,m.groups());w.click(x+ww//2,y+hh//2)
        w.until('saved after physical click on Save',lambda:p.stat().st_mtime_ns!=before and 'Saved ' in (w.status() or ''))
        print('PHYSICAL',json.loads(p.read_text())['items'][-1]['pattern'])
    with opened(p,t+'-again') as w:
        show(w,'Linear Pattern 1');print('REOPEN',fields(w.ui())[3])
if __name__=='__main__':wrap(run)

