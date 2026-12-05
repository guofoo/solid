from meet import *
def fields(t):
    return [(m[1],m[2] or '') for m in re.finditer(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',t)]
def typ(w,i,s):
    n,old=fields(w.ui())[i]
    assert 'handled:' in w.rc('ui','type',f'node={n}',f't={s}','from=0',f'to={len(old)}')
def snap(w,row):
    t=w.ui();return [b for b in re.findall('button "([^"]*)"',t) if b.startswith(row)],fields(t)[:8],('checking exact' in t),w.status()
def run(is_simple):
    t='count-'+('linear' if is_simple else 'sheave')
    p=WORK/(t+'.solid')
    if is_simple: fixture(t,base()+[pattern()])
    else:shutil.copy(ROOT/'docs/notes/2026-12-03/review-l-probes/win/sheave-pattern.solid',p)
    row='Linear Pattern 1' if is_simple else 'Circular Pattern 1'
    with opened(p,t) as w:
        w.pressp(row);print('OPEN',snap(w,row))
        f=fields(w.ui());i=next(i for i,(_,v) in enumerate(f) if v=='4')
        typ(w,i,'5');print('DRAFT',snap(w,row));w.until('partial pattern result',lambda:any(row+' (' in b and 'cut)' in b for b in w.buttons()) or any(row+' (failed)' in b for b in w.buttons()))
        print('ANSWER',snap(w,row));w.key('ReturnKey');print('RETURN',snap(w,row));w.settled()
        d=w.save();print('SAVED',next(j for j in d['items'] if j['name']==row)['pattern'],row)
    with opened(p,t+'-reopen') as w:
        w.settled();w.pressp(row);print('REOPEN',snap(w,row))
if __name__=='__main__':
    for simple in (False,True):wrap(run,simple)

