from cutter_skin import *
def run(tag,y,h,r,supp):
    t='floorcheck-'+tag;g=json.loads((WORK/'cutter-floor-plane.solid').read_text())['items']
    cut=next(i for i in g if i['name']=='Cutter');cut['position'][1]=y;cut['shape']['height']=h
    fil=next(i for i in g if i['name']=='Tool fillet');fil['fillet']['radius']=r;fil['suppressed']=supp
    f=fixture(t,g);H=y-h/2;print('CASE',tag,H)
    cmd=[OUT/'mutant/src/target/release/review-n-examine', f, 'frames'];res=subprocess.run(cmd,env=dict(os.environ,REVIEW_N_HANG=str(HANG)),capture_output=True,text=True,timeout=HANG);print('RECIPE',tag,res.stdout.strip(),res.stderr.strip())
    with opened(f,t) as w:
        x=show(w,'Cut pocket');row(w,'Plane 1')
        def readable():
            tx=w.ui();btn=next(b for b in re.findall(r'button "([^"]*)"',tx) if b.startswith('Plane 1'))
            if any(s in btn for s in ('(failed)','(waiting)')):return (btn,fields(tx),w.texts('failed','waits','geometry')[-3:])
            if 'Finding plane' in tx or '(checking)' in tx or 'updating...' in tx:return None
            if len(fields(tx))<6:return None
            return (btn,fields(tx),w.texts('failed','waits','geometry')[-3:])
        q=w.until('plane result or named failure',readable);print('WINDOW',tag,'expected',H,'cut',x,'plane',q)
        w.press('Sketch on Face');print('SKETCH ON PLANE',tag,w.status(),w.texts('could not','needs','ready','position')[-3:])
        if 'Finish Sketch' in w.buttons():w.press('Finish Sketch')
        snapframe(w,t)
if __name__=='__main__':
    for case in [('base',10,20,2,False),('translated',13,20,2,False),('shorter',13,16,2,False),('unrounded',13,16,2,True)]:wrap(run,*case)

