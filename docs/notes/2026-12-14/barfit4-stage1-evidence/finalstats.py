from banalysis import *
def tab(name):return list(csv.DictReader((report/(name+'.tsv')).open(),delimiter='\t'))
def verifyA():
 aa=tab('A');checks=[]
 for r in aa:
  doc=r['doc'];d=windows/('A-'+doc);marks=json.loads((d/'marks.json').read_text());action=r['action'];wd=r['width']
  if not r['omitted']:continue
  for name in r['omitted'].split(', '):
   j=[n.split(' (')[0] for n in marks].index(name)
   if action=='open':
    path=windows/f'open-{doc}-{wd}-{j}'
    pre='open';post='pick'
   else:
    path=windows/('X-'+doc);post=action+'-'+wd+'-to'+str(j);pre=post+'-before'
   t=textat(path,post)
   comparison=textat(d,'select'+str(j)+'-'+wd)
   key='194' if 'failed' in marks[j] else '135'
   changed=status(t)!=status(textat(path,pre))
   checks.append(dict(doc=doc,wd=wd,case=action,target=name,match_start=r['bar']==status(textat(path,pre)),match_end=status(t)==status(comparison),match_panel=node(t,key)[0]==node(comparison,key)[0],changed=changed,evidence=path.name+'/'+post,after=status(t)))
 table('A-clicks',checks)
 for key in ['match_start','match_end','match_panel','changed']:print(key,Counter(row[key] for row in checks))
 for r in checks:
  if not all(r[k] for k in ['match_start','match_end','match_panel']):print('mismatch',r['evidence'])
 print('false',Counter((r['kind'],r['action'].rstrip('01234')) for r in aa if r['omitted']))
 print('unmarked',Counter((r['kind'],r['doc']) for r in aa if r['no_caption_mark']))
 print('plain',Counter((r['width'],r['kind']) for r in aa if r['doc']!='reverse'))
 print('other selected',Counter(r['selection'] for r in aa if r['kind']=='other'))
 print('scroll',Counter(r['row'] for r in tab('panels') if r['scroll']=='yes'))
 print('owners',Counter(r['kind'] for r in aa if r['selection']!='none' and r['selection']!='unmarked' and r['selection']!='sketch open'))
 with Metric() as m:
  for s in [more,'More in Properties for this row','More in Properties here and on other marked rows','More in Properties for the marked rows','More in Properties for this row and the Union in Part 1','Renamed to '+('Mounting '*300).strip()]:
   print('width',s[:60],m.shape(s))
def verifyB():
 rows=[]
 with Metric() as m:
  for wd in [760,1000,1320]:
   for kind in ['','full','mixed']:
    d=windows/('event'+kind+str(wd))
    expected=node(textat(d,'repeat'),'1db')[0]
    for f in ['finish','after','repeat']:
     rows.append(readcell(d,f,wd,expected,m))
   for k in ['0','3']:
    d=windows/('face'+k)
    expected=node(textat(d,'answer1320'),'1db')[0]
    rows.append(readcell(d,'answer'+str(wd),wd,expected,m))
   for d in sorted(windows.glob('route-*-'+str(wd))):
    tool=d.name.split('-')[1]
    expected=node(textat(windows/('B-plain'+('under' if tool in ('Sweep','Loft','Hole') else 'mixed')+'-1320'),'finish'),'1db')[0]
    if tool=='Hole':expected=expected.replace('3 degrees','5 degrees')
    rows.append(readcell(d,'settled',wd,expected,m))
 table('B-extra',rows)
 print('extra',Counter((r['action'],r['outcome']) for r in rows))
 print('B loss',Counter((r['action'],r['possible_line'],r['possible'].endswith('…')) for r in tab('B') if r['outcome']=='lost'))
 print('event',Counter((r['action'],r['outcome'],r['free']) for r in rows if r['action']=='after'))
 print('B overall',Counter((r['outcome']) for r in tab('B')+tab('B-hand')+rows if not (r['action']=='finish' and r['window'].startswith('event'))))
if __name__=='__main__':verifyB();verifyA()
