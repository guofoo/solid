from window import *
n=os.environ['REVIEW_NAME']; x0,y0,x1,y1,steps=map(int,os.environ['REVIEW_DRAG'].split(','))
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch');status()
rc('mouse','k=move',f'x={x0}',f'y={y0}','wait=1'); rc('mouse','k=down',f'x={x0}',f'y={y0}','wait=1')
for i in range(1,steps+1):
    x=x0+(x1-x0)*i/steps; y=y0+(y1-y0)*i/steps
    rc('mouse','k=move',f'x={round(x)}',f'y={round(y)}','wait=1')
rc('mouse','k=up',f'x={x1}',f'y={y1}','wait=1')
t=status(); print([l.strip()[:200] for l in t.splitlines() if '#1d4' in l or 'Point 3' in l])
print(rc('grab','scale=1','out='+str(out/(n+'.png'))),flush=True)
save(n+'.solid',n+'-saved')
