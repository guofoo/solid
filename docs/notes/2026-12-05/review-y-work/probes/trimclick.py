from window import *
n=os.environ['REVIEW_NAME']; x,y=map(int,os.environ['REVIEW_CLICKS'].split(','))
waitfor(lambda t:'button "Sketch 1"' in t,'file opened')
press('Sketch 1');press('Edit Sketch');print('BEFORE');status();press('Trim');click(x,y);print('AFTER');status();snap(n+'-cut')
print(rc('grab','scale=1','out='+str(out/(n+'-cut.png'))),flush=True)
save(n+'.solid',n+'-saved')
