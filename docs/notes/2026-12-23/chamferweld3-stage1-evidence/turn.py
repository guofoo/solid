from pathlib import Path
import ast,collections
p=Path(__file__).parent
def read(tag):
 return {r[1]:r[2:] for r in [line.split('\t') for line in (p/(tag+'rows.out')).read_text().splitlines() if line.startswith('ROW\t')]}
def flags(row):
 centre=max(abs(x-y) for x,y in zip(ast.literal_eval(row[7]),ast.literal_eval(row[8])))
 return (abs(float(row[1])-float(row[2]))>float(row[3]),abs(float(row[4])-float(row[5]))>float(row[6]),centre>float(row[9])),centre
b=read('O'); a=read('head')
c=collections.Counter()
with (p/'turns.tsv').open('w') as f:
 print('case','route','miss','head_doubt','ordinary_doubt','head_v_a_c_out','ordinary_v_a_c_out','same',sep='\t',file=f)
 for k,r in b.items():
  if k not in a:continue
  x,h=flags(a[k]);y,m=flags(r)
  print(k,r[0],m,a[k][-1],r[-1],x,y,a[k]==r,sep='\t',file=f)
  c[x,y,a[k]==r]+=1
print(len(a),len(b),c)
print(collections.Counter((name.split()[0],name.split()[-2],flags(r)[0]) for name,r in b.items() if any(flags(r)[0])))
