from cutter_skin import *
def run():
    t='cutter-floor-plane';p=create(t)
    with opened(p,t) as w:
        show(w,'Cut pocket');w.key('Escape');w.press('Top');w.press('Fit');point(w,1,0,(48,22,40))
        print('FACE',w.status());w.press('Plane');expect_row(w,'Plane 1')
        def station(n,expect):
            show(w,'Cut pocket');row(w,'Plane 1')
            data=w.save();pl=next(i for i in data['items'] if i['name']=='Plane 1')
            print('PLANE',n,'expected floor y',expect,fields(w.ui()),w.texts('origin','normal','support','Cutter')[-6:],pl)
            snapframe(w,t+'-'+n)
        station('original',0)
        row(w,'Cutter');print('CUTTER PARAM',fields(w.ui()));enter(w,5,'13');station('translated',3)
        row(w,'Cutter');enter(w,2,'12');station('shortened',7)
        row(w,'Tool fillet');w.press('Suppress');print('SUPPRESS',w.status());station('suppressed',7)
        row(w,'Tool fillet');print('BUTTONS',w.buttons()[-18:])
        if 'Unsuppress' in w.buttons():w.press('Unsuppress')
        elif 'Enable' in w.buttons():w.press('Enable')
        else:w.press('Undo')
        station('restored',7)
    with opened(p,t+'-again') as w:
        row(w,'Plane 1');print('REOPEN',fields(w.ui()),w.texts('origin','normal','support','Cutter')[-6:])
if __name__=='__main__':wrap(run)

