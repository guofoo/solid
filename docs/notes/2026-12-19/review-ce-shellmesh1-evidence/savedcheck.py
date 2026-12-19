import math
def roots(who):
 return {(a[1],a[4]):a for a in [r.split('\t') for r in open(who+'.files')] if a[0]=='row' and a[2]==a[3]}
a,b=roots('main'),roots('head')
print("file\tfeature\tsmooth hand\tmain\thead\texact")
for (file,feature),row in a.items():
 count=int(file.split('-')[1]);length=26 if count==2 else 28
 v=24000-38*18*length
 h=v-4*math.pi
 truth={'Shell 1':v,'Hole 1':h,'Cut 1':v-16,'Fillet 1':v+length*(1-math.pi/4),'Chamfer 1':v+length/2,'Extrude 1':16,'Mirror 1':2*h,'Linear Pattern 1':3*h}[feature]
 print(file,feature,truth,row[9],b[file,feature][9],row[8],sep='\t')
 assert abs(float(row[9])-truth)<(1e-7 if row[8]=='true' else .05)
 assert row[9]==b[file,feature][9]
