from draft import *
# Rebuild a cut flange; change its stock height while the downstream body is still checking.
t='size-in-flight';p=WORK/(t+'.solid');shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid',p)
with opened(p,t) as w:
    w.pressp('Extrude 1');print('BEFORE',snap(w,'Chamfer 1'));i=next(i for i,(_,v) in enumerate(fields(w.ui())) if v=='36')
    typ(w,i,'39');print('TYPED',snap(w,'Chamfer 1'));w.key('ReturnKey');print('RETURN',w.status());print('SAVED',next(j['extrude'] for j in w.save()['items'] if j['name']=='Extrude 1'))
with opened(p,t+'-reopen') as w:
    w.pressp('Extrude 1');print('REOPEN',fields(w.ui())[:5],w.exact())

