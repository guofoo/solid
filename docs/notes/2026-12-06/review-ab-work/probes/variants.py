import json,sys,copy
src=json.load(open(sys.argv[1])); out=sys.argv[2]
def by(d,i): return next(x for x in d['items'] if x['id']==i)
def mk(name, f):
    d=copy.deepcopy(src); f(d); json.dump(d,open(f"{out}/{name}.solid",'w'),indent=2)
def sup(i): return lambda d: by(d,i).__setitem__('suppressed',True)
def drop10(d):
    d['items']=[x for x in d['items'] if x['id']!=10]; by(d,24)['combine']['inputs'][0]=9
def lin(axis,sp,n,source): return {"source":source,"whole_body":False,"type":"linear","axis":axis,"spacing":sp,"count":n}
def circ(n,source): return {"source":source,"whole_body":False,"type":"circular","axis":"y","center":[0.0,0.0,0.0],"angle":360.0,"count":n}
def set9(kind,val):
    def f(d):
        it=by(d,9); it.pop('mirror',None); it[kind]=val
    return f
def set10(kind,val):
    def f(d):
        it=by(d,10); it.pop('mirror',None); it[kind]=val
    return f
def both(*fs):
    def f(d):
        for g in fs: g(d)
    return f
mir_xy9={"source":9,"whole_body":False,"plane":"xy","offset":0.0,"keep":True}
mir_yz8={"source":8,"whole_body":False,"plane":"yz","offset":0.0,"keep":True}
shapes={
 'MM': lambda d: None,
 'M':  drop10,
 'L':  both(set9('pattern',lin('x',-20.0,2,8)),drop10),
 'C':  both(set9('pattern',circ(2,8)),drop10),
 'LL': both(set9('pattern',lin('x',-20.0,2,8)),set10('pattern',lin('z',44.0,2,9))),
 'ML': both(set9('pattern',lin('x',-20.0,2,8)),set10('mirror',mir_xy9)),
 'LM': both(set10('pattern',lin('z',44.0,2,9))),
 'CM': both(set10('pattern',circ(2,9))),
}
for s,f in shapes.items():
    mk(f"{s}-on",f)
    mk(f"{s}-seedsup",both(f,sup(8)))
    mk(f"{s}-m1sup",both(f,sup(9)))
    mk(f"{s}-seedfail",both(f,lambda d: by(d,8)['pick_names'][0]['faces'][0]['parents'][0].__setitem__('role','outline 9')))
mk("none", lambda d: (d.__setitem__('items',[x for x in d['items'] if x['id'] not in (8,9,10)]), by(d,24)['combine']['inputs'].__setitem__(0,18)))
