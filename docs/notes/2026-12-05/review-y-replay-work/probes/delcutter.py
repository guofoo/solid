from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch');status()
def msg():
    t=ui(); return [l.strip()[l.strip().find('"'):][:400] for l in t.splitlines() if '#1d4' in l]
press('Trim'); click(846,450); print('TRIM',msg()); status()
press('Pick'); click(715,345); print('SELECT',msg()); press('Delete'); print('DELETE',msg()); status()
print(rc('grab','scale=1','out='+str(out/(n+'.png'))),flush=True)
save(n+'.solid',n+'-saved')
