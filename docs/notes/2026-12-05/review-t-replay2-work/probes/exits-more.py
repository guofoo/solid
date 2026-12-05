from window import *
n=os.environ['REVIEW_NAME'];a=n.split('exit2-')[-1]
waitfor(lambda t:'button "Sketch 1"' in t,'tree');press('Sketch 1');press('Edit Sketch');save(n+'.solid',n+'-pre');press('Trim')
if a=='undo':
 click(580,649);status();snap(n+'-firstcut');press('Undo')
elif a=='menu':
 rc('mouse','k=click','x=95','y=186','b=1','wait=1');print(rc('ui','act','q=role=menu_item name="Rename"','press','wait=1'))
elif a=='other-row':
 press('Sketch 2')
elif a=='delete-button':press('Delete')
print('AFTER');status();snap(n+'-exit')
save(n+'.solid',n+'-immediate');click(580,649);print('FOLLOW');status();save(n+'.solid',n+'-next')
