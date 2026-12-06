import json,sys,copy
src=json.load(open(sys.argv[1])); out=sys.argv[2]
def by(d,i): return next(x for x in d['items'] if x['id']==i)
def mk(name,*fs):
    d=copy.deepcopy(src)
    for f in fs: f(d)
    json.dump(d,open(f"{out}/{name}.solid",'w'),indent=2)
def sup(i): return lambda d: by(d,i).__setitem__('suppressed',True)
def face9(off):
    def f(d):
        it=by(d,9); it['mirror']={"source":8,"whole_body":False,"plane":"face","offset":off,"keep":True}
        it['pick_names']=[{"faces":[{"item":2,"role":"side","curve":2}],"description":"the side of Extrude 1 along Line 2","curve_labels":["Line 2"]}]
    return f
def plane9(role):
    def f(d):
        d['items'].append({"id":30,"name":"Plane 1","plane":{"offset":0.0,"base":"yz"},"position":[0.0,0.0,0.0],"rotation":[0.0,0.0,0.0],"color":[200,200,200],"visible":True})
        d['next_id']=31
        it=by(d,9); it['mirror']={"source":8,"whole_body":False,"plane":"face","offset":0.0,"keep":True}
        it['pick_names']=[{"faces":[{"item":30,"role":role}],"description":"Plane 1","curve_labels":[None]}]
    return f
def h2dia(dd): return lambda d: by(d,18)['hole'].__setitem__('diameter',dd)
def noholes(d):
    for i in (8,9,10): sup(i)(d)
for off in (-70.0,70.0):
    t=f"F{int(abs(off))}{'n' if off<0 else 'p'}"
    mk(f"{t}-on",face9(off),sup(10)); mk(f"{t}-seedsup",face9(off),sup(10),sup(8))
for role in ("plane","face"):
    mk(f"R{role}-on",plane9(role),sup(10)); mk(f"R{role}-seedsup",plane9(role),sup(10),sup(8))
mk("Y-on",sup(10)); mk("Y-seedsup",sup(10),sup(8))   # principal yz, one deep, Mirror 2 suppressed
mk("D6-allsup",h2dia(6.0),noholes); mk("D6-seedsup",h2dia(6.0),sup(8)); mk("allsup",noholes)
