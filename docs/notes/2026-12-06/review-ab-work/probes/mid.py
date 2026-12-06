import json, itertools, math
out='/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/parts/mid'
def it(i,name,**k):
    d=dict(id=i,name=name); d.update(k); d.update(position=[0.0,0.0,0.0],rotation=[0.0,0.0,0.0],color=[138,160,186],visible=True); return d
top=lambda a:[{"faces":[{"item":1,"role":"top"}],"description":"the top of Block","curve_labels":[None],"anchor":a}]
def mirror(i,name,src,plane): return it(i,name,mirror={"source":src,"whole_body":False,"plane":plane,"offset":0.0,"keep":True},suppressed=False)
def rpm(i,name,src,planeid,base): 
    d=mirror(i,name,src,base); d['plane_link']={"plane":planeid,"separate":False}; return d
def lin(i,name,src): return it(i,name,pattern={"source":src,"whole_body":False,"type":"linear","axis":"x","spacing":70.0,"count":2},suppressed=False)
chains={
 'A':[('M','yz'),('M','xy'),('L',None)],
 'B':[('P','yz',0.0),('M','xy'),('L',None)],
 'C':[('M','yz'),('P','xy',0.0),('L',None)],
 'D':[('M','yz'),('M','xy'),('P','yz',40.0)],
}
offs={'none':(),'1':(1,),'2':(2,),'3':(3,),'12':(1,2),'13':(1,3),'23':(2,3)}
expect={}
for c,ch in chains.items():
  for o,os_ in offs.items():
    items=[it(1,'Block',shape={"type":"box","width":300.0,"height":20.0,"depth":200.0}),
           it(2,'Hole 2',pick_names=top([-100.0,10.0,-70.0]),hole={"source":1,"diameter":10.0,"depth":3.0,"at":{"point":[-100.0,10.0,-70.0],"normal":[0.0,1.0,0.0]}},suppressed=False),
           it(3,'Hole 1',pick_names=top([20.0,10.0,30.0]),hole={"source":2,"diameter":6.0,"depth":5.0,"at":{"point":[20.0,10.0,30.0],"normal":[0.0,1.0,0.0]}},suppressed=False)]
    nid=10; src=3; pid=20
    for k,r in enumerate(ch,1):
        name=f'R{k}'
        if r[0]=='M': x=mirror(nid,name,src,r[1])
        elif r[0]=='L': x=lin(nid,name,src)
        else:
            items.append(it(pid,f'Plane {k}',plane={"offset":r[2],"base":r[1]})); x=rpm(nid,name,src,pid,r[1]); pid+=1
        x['suppressed']= k in os_
        items.append(x); src=nid; nid+=1
    json.dump(dict(format='solid-document',version=29,units='mm',next_id=30,items=items),open(f'{out}/{c}-{o}.solid','w'),indent=2)
    # the rule: holes = 1 * product of factors of live repeats up to the first off
    n=1
    for k in range(1,4):
        if k in os_: break
        n*=2
    expect[f'{c}-{o}']=round(1200000-math.pi*25*3-n*math.pi*9*5,3)
json.dump(expect,open(f'{out}/expect.json','w'),indent=1)
print(expect)
