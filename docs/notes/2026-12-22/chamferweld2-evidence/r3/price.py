from ds import *
def misses(r):
 return [abs(float(r[i])-float(r[i+1])) for i in [1,4]]+[max(abs(x-y) for x,y in zip(ast.literal_eval(r[7]),ast.literal_eval(r[8])))]
def errors(r):return [float(r[i]) for i in [3,6,9]]
def ratio(num,den):
 return num/den if den!=0 else None
def step(x):return 10**math.ceil(math.log10(max(.001,2*x)))
def price(r):
 if r[0]=='failed':return []
 return [ratio(u,v) for u,v in zip(errors(r),misses(r))]
def checks(file):
 a=full('reference');b=full(file)
 print(len(a),len(b))
 print('changes route',sum(a[k][0]!=r[0] for k,r in b.items()))
 print('miss',sum(r[0]!='failed' and r[11]=='false' for r in b.values()))
 for k,r in b.items():
  old=a[k]
  if r[0]!='failed' and old[11]=='true' and any(step(x)>step(y) for x,y in zip(errors(r),errors(old))):
   print('step',k,errors(r),errors(old))
if __name__=='__main__':
 checks(sys.argv[1])
