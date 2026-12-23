import resource,os,math,csv
from pathlib import Path
resource.setrlimit(resource.RLIMIT_CPU,(10,10))
s=Path(os.environ['S'])
rows=[x.split('\t')[1:] for x in (s/'probe_figures.out').read_text().splitlines() if x.startswith('ROW\t')]
with (s/'mitres.tsv').open('w') as m,(s/'flush.tsv').open('w') as f:
 print('case entry exact planeV planeA shownV shownA stepV stepA'.replace(' ','\t'),file=m)
 print('shape slope wall inset length width height entry handV handA route rawV rawA shownV shownA stepV stepA nearest_mm refusal'.replace(' ','\t'),file=f)
 for row in rows:
  if row[10:11]==['refused']:row=row[:11]+['']*7+row[11:]
  elif len(row)==18:row+=['']
  print(*row,sep='\t',file=m if len(row)==9 else f)
assert len(rows)==82
with (s/'outward.tsv').open('w') as f:
 print('mode option amount planeV actualV dropInwardV difference'.replace(' ','\t'),file=f)
 for row in csv.DictReader((s/'guards.tsv').open(),delimiter='\t'):
  if row['mode'] not in ('0','1'):continue
  t=float(row['distance'])
  a=math.hypot(.25,1.)
  floor=0 if row['mode']=='1' and row['option']=='true' else -t
  trapezoid=(160+(1+a)*t-.25*floor+150+(1+a-.25)*t)*(40+t-floor)/2
  raised=12*(150+2*t)+.125*(t*(1-(a-1)*4))**2
  v=trapezoid*(140+2*t)+raised*(70+2*t)-(994000 if row['mode']=='1' else 0)
  before,after=[float(row[k+'_volume'][3:-1]) for k in ('base','drop')]
  print(row['mode'],row['option'],t,v,before,after,before-v,sep='\t',file=f)
