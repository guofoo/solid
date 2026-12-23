import sys,os,ast,math
os.chdir(os.environ['S'])
def data(path):
 return {a[1]:a[2:] for l in open(path+'.log') if l.startswith('ROW\t') for a in [l.rstrip().split('\t')]}
def compare(a,b,idx):
 da,db=map(data,(a,b))
 print(a,len(da),b,len(db))
 for key,aa in da.items():
  bb=db.get(key,[])
  if len(aa)<idx+12 or len(bb)<idx+12:print(key,aa[:idx+1],bb[:idx+1]);continue
  if idx==7:
   if aa[6]!=bb[6] or aa[1]!='false' or aa[4]!='true' or aa[5]!='1':print('check',key,aa[:7],bb[:7])
   for name,f in [(a,aa),(b,bb)]:
    if f[9]=='NA' or abs(float(f[9])-float(f[0]))>float(f[10]):print(name,key,f[0],f[9:11])
  if idx==1 and aa[0]!=bb[1] and aa[1]!=bb[1]: print(key,*aa[:2],bb[1])
if __name__=='__main__':compare(sys.argv[1],sys.argv[2],int(sys.argv[3]))
