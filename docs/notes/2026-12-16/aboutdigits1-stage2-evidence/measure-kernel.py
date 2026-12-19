import os,pathlib,re
p=pathlib.Path(os.environ['REPORT'])
for l in open(p/'integrals.txt'):
 if re.match('[12] V=',l):
  k=int(l[0]);v=float(re.search('V=(.*?) A=',l)[1]);truth=5012.0946917035*k**3
  print(k,'raw',v,'reference',truth,'delta',v-truth,'printed delta',round(v,3)-truth)
  total=0
 elif l.startswith('face '):
  if int(l.split()[1]) in (6,7,8,10):total+=float(re.search('diff=(.*?) points=',l)[1])
 elif l.startswith('tri V'):print('inner area error',total,'tri V',l.split()[2])
