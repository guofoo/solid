from roads import *
d=data(fourth/'kind-head-mixedlong-input.solid')
p=d['items'][-1]['pick_names'][0]
t=[3,'Locating lugs','linear_grid']
bad=p['removed_repeats'][0]
for k,rows in [('bare',[bad,3]),('reverse',[3,bad]),('float',[bad,[3.0]]),('decimal',[3.0,bad]),('string',[['3'],bad]),('negative',[-3,bad]),('huge',[2**60,bad]),('triple',[t,3,bad]),('list',[[[3]],bad]),('other',[[4,'Locating lugs','linear_row'],bad,3]),('single',[bad]),('double',[3,[3],t])]:
 p['removed_repeats']=rows
 try:grid(k,'head',make('ids-'+k,d))
 except Exception:traceback.print_exc()
# independent ids in a nested pick
z=data(E/'side-double/one.solid')
p=z['items'][-1]['pick_names'][0]
p['removed_repeats']+=[[4,'Linear Pattern 1','linear_row'],4]
try:grid('nested','head',make('ids-nested',z))
except Exception:traceback.print_exc()
