from terraces import *
def build(mode,d,op):
    sk,stock,_,_=multipoint(2,20)
    sk['sketch'].update(next_ids=[2,1,1],points=[dict(id=1,at=[-10.,6.])]);stock['shape']['width']=80
    g=[sk,stock,box(3,'Rear spine',80,16,3,(0,28,13.5)),item(4,'Spine union',combine=dict(mode='union',inputs=[2,3])),box(5,'Raised cover',30,4,27,(15,30,-1.5)),item(6,'Covered floor',combine=dict(mode='union',inputs=[4,5]))]
    h=hole(7,6,(-10,20,-6),4.,d)
    if mode=='sketch':h['hole'].pop('at');h['hole'].update(sketch=1,**{'from':'front'})
    g.append(h)
    if op=='linear':g.append(item(8,'Copies',pattern=dict(source=7,type='linear',axis='x',spacing=20.,count=2,whole_body=False)))
    elif op=='mirror':g.append(item(8,'Copies',mirror=dict(source=7,plane='yz',offset=0.,keep=True,whole_body=False)))
    else:g.append(item(8,'Copies',pattern=dict(source=7,type='circular',axis='y',center=[0,0,-6],angle=360.,count=2,whole_body=False)))
    return g
def case(mode,d,op):
    t=f'covercheck-{mode}-{d}-{op}';g=build(mode,d,op);p=fixture(t,g)
    with opened(p,t) as w:
        a=show(w,'Covered floor');b=show(w,g[-2]['name']);c=show(w,'Copies');print('COVER',t,'stock',a,'seed',b,'actual',c,'expected',55080-8*pi*(min(20,d) if d is not None else 20),w.texts('cut)','off the part','begins')[-3:])
        saved(w);snapframe(w,t)
        env=w.env
    stl=p.with_suffix('.stl');r=subprocess.run([APP,'--export-stl',stl,p],env=env,timeout=HANG,capture_output=True,text=True);print('STL',t,r.returncode,r.stdout.strip());r.check_returncode()
    tri=triangles(stl)
    for x in (-10,10,16):print('COVER RAY',t,x,sections(tri,1,(x+.01,-5.98)))
if __name__=='__main__':
    for d in (6.,14.,None):
        for op in ('linear','circular','mirror'):
            for mode in ('face','sketch'):wrap(case,mode,d,op)

