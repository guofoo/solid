from bar import *
for z in [0,10000,1000000,10000000]:
 a=json.load(open(p/'parts/round-1-lin40.solid'));b=a['items'][-1];b['pattern']['axis']='z';b['position'][2]=z
 n='ZDigits'+str(z);(p/'parts'/(n+'.solid')).write_text(json.dumps(a))
 for side in ['h','b']:visit(side,'a',n,483,'z')
for x in [10000,100000,1000000]:
 a=json.load(open(p/'parts/round-1-lin40.solid'));a['items'][-1]['position'][0]=x
 n='XDigits'+str(x);(p/'parts'/(n+'.solid')).write_text(json.dumps(a))
 for side in ['h','b']:visit(side,'a',n,760,'x')
for n in ['LocalNarrowWall-1-2','LocalNarrowWall-100-2','LocalNarrowWall-100-1','LocalNarrowWall-100-3']:
 for mode in ['m','a']:
  for side in ['h','b']:visit(side,mode,n,1320,'n')
for n in ['Slit','TinyV','Plate','Pin','Oblique','Sliver']:
 for w in [483,760,1320]:
  visit('h','a',n,w,'ex')
