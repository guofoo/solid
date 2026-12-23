from pathlib import Path
import os,sys,collections
def data(stem):
 out={};g=[]
 for line in (Path(os.environ['W'])/(stem+'.out')).read_text().splitlines():
  if line.startswith('GAP '):g.append(line[4:])
  if 'CASE\t' in line:
   line=line[line.index('CASE\t'):] 
   r=line.split('\t')
   out[r[1]]=(r[2:],g);g=[]
 return out
if __name__=='__main__':
 d=data(sys.argv[1])
 bad=collections.Counter()
 for k,(r,g) in d.items():
  if k.endswith('open'):continue
  if r[0]!='failed' and r[11]=='false':
   bad[k.split()[0]]+=1
   if len(sys.argv)>2:print(k,r[0],float(r[1])-float(r[2]),float(r[4])-float(r[5]),str(g)[:115])
 print(len(d),bad)
