from special import *
def go(tool):
    t='f3b-'+tool.replace(' ',''); p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); row(w,'Box 2'); s0=state(w,t+'0')
        w.press(tool); s1=state(w,t+'1'); vals=[v for _,v in fields(w.ui())]
        print(f'F3B {t}: before {s0}\n   pressed: {s1}\n   fields: {vals[:6]}', flush=True)
        if '20' in vals:
            field(w, vals.index('20'), '33'); w.settled(); print('   Width 33 + Return:', state(w,t+'2'), flush=True)
            d=w.save(); print('   saved Box 2:', [ {k:v for k,v in i.items() if k in ('size','shape','params')} for i in d['items'] if i['name']=='Box 2'], flush=True)
for tool in ('Mirror','Plane','Revolve'): wrap(go,tool)
