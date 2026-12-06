from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch');status()
def msg():
    t=ui(); return [l.strip()[l.strip().find('"'):][:400] for l in t.splitlines() if '#1d4' in l]
for (x,y) in [(454,500),(879,485)]:
    click(x,y); print('SELECT',x,y,msg()); press('Delete'); print('DELETE',msg()); status()
save(n+'.solid',n+'-unchorded')
press('Trim')
for (x,y) in [(518,410),(829,423)]:
    click(x,y); print('TRIM',x,y,msg()); status()
print(rc('grab','scale=1','out='+str(out/(n+'.png'))),flush=True)
save(n+'.solid',n+'-trimmed')
