from design import *
from skew import show
def make():
    t='plane-repeat';p=fixture(t,base())
    with opened(p,t) as w:
        show(w,'Hole 1');w.key('Escape');w.press('Plane');print('BASE',w.buttons()[-12:]);w.press('Plane from Right');expect_row(w,'Plane 1');saved(w)
    return p
def run(ex):
    t='plane-repeat-'+ex;p=open_stage(t,'plane-repeat')
    with opened(p,t) as w:
        show(w,'Hole 1')
        if ex=='pre':
            row(w,'Hole 1');rr(w,'Plane 1',True);w.press('Mirror')
        else:
            w.key('Escape');w.press('Mirror');row(w,'Hole 1');row(w,'Plane 1');print('PICKS',ex,four(w,t+'-picks'))
            if ex=='esc':w.key('Escape')
            if ex=='empty':empty(w)
            if ex=='plane-command':w.press('Plane')
            if ex=='undo':w.press('Undo')
            if ex in ('apply','move'):w.press('Apply')
        if ex in ('pre','apply','move'):
            def result():
                if any(b.startswith('Mirror 1') for b in w.buttons()):return 'row'
                if not any(b=='Apply' for b in w.buttons()) and any(k in (w.status() or '').lower() for k in ('select','pick','no room','not ')):return w.status()
            r=w.until('mirror or explicit refusal',result);print('RESULT',ex,r,w.status(),w.buttons()[-14:])
            if r=='row':
                print('MIRROR',ex,show(w,'Mirror 1'),fields(w.ui())[:5]);saved(w)
                if ex=='move':
                    for dist in (5,0):
                        row(w,'Plane 1');enter(w,2,str(dist));print('MOVE',ex,dist,show(w,'Mirror 1'),w.buttons()[-10:],w.texts('volume','off the part','nothing')[-4:])
                        print('SEED',show(w,'Hole 1'));saved(w)
        print('BEFORE DELETE',ex,four(w,t+'-delete'));w.press('Delete');print('DELETE',ex,w.status(),[b for b in w.buttons() if b.startswith('Delete ')],w.texts('and what','goes with')[-3:])
        if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
        saved(w)
if __name__=='__main__':
    make()
    for ex in ('pre','apply','esc','empty','undo','plane-command','move'):wrap(run,ex)

