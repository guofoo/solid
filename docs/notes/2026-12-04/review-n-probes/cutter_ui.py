from cutter_skin import *
def build():
    t='cutter-ui';p=blank(t)
    with opened(p,t) as w:
        primitive(w,'Box','Box 1',(48,22,40),(0,7,0));row(w,'Box 1');enter(w,0,'Stock')
        primitive(w,'Box','Box 1',(40,20,30),(0,10,0));row(w,'Box 1');enter(w,0,'Cutter')
        row(w,'Cutter');w.press('Fillet');expect_row(w,'Fillet 1');row(w,'Fillet 1');enter(w,1,'6');enter(w,0,'Tool fillet');print('FILLET',show(w,'Tool fillet'))
        combine(w,'Cut','Stock','Tool fillet','Cut 1');row(w,'Cut 1');enter(w,0,'Cut pocket');print('INITIAL',show(w,'Cut pocket'));saved(w)
    for ex in ('row','face','undo'):
        t='cutter-ui-'+ex;q=open_stage(t,'cutter-ui')
        with opened(q,t) as w:
            print('ORIGINAL',show(w,'Cut pocket'));w.key('Escape');w.press('Top');w.press('Fit');point(w,1,0,(48,22,40))
            if ex=='row':row(w,'Cutter')
            print('BEFORE',t,four(w,t+'-before'),w.texts('Selected')[:4]);w.press('Delete')
            print('AFTER',t,w.status(),w.texts('Delete Cutter','Removed','Delete Cut pocket'),[b for b in w.buttons() if b.startswith('Delete ') or b=='Cancel'])
            if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
            if ex=='undo':w.press('Undo')
            saved(w)
        with opened(q,t+'-reopen') as w:
            print('REOPEN',t,w.names(),show(w,'Stock' if ex=='face' else 'Cut pocket'));w.press('Undo');print('REOPEN UNDO',w.status(),w.names())
if __name__=='__main__':wrap(build)

