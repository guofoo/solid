from labels import *
import collections,csv
def geometry(sk,c):
 p={i['id']:i['at'] for i in sk['points']}
 lines={i['id']:i for i in sk['curves']}
 def ends(i):
  l=lines[i]
  return p[l['a']],p[l['b']]
 def direction(i):
  a,b=ends(i);return math.atan2(b[1]-a[1],b[0]-a[0])
 k=c['type']
 if k=='length':return math.dist(*ends(c['curve']))
 if k=='distance':return math.dist(p[c['a']],p[c['b']])
 if k=='angle':return abs(math.degrees(direction(c['b'])-direction(c['a'])))
 if k=='distance_to_round':return math.dist(p[c['point']],p[lines[c['rim']]['center']])
 curve=lines[c['curve']]
 if k=='radius':return math.dist(p[curve['center']],p[curve['start']])
 if k=='diameter':return curve['radius']*2
 if k in ['diameter_to_line','distance_to_line']:
  a,b=ends(c['curve']);x,y=p[c['point']]
  return (2 if k=='diameter_to_line' else 1)*abs((x-a[0])*(b[1]-a[1])-(y-a[1])*(b[0]-a[0]))/math.dist(a,b)
 raise ValueError(k)
def verify():
 problems=collections.defaultdict(list)
 modes='fast size tab click save reject plain escape'.split()
 rows=csv.writer((D/'observations.tsv').open('w'),delimiter='\t')
 rows.writerow(['window','type','value','computed','step','bar','selection','focus','Value','selection range','Size'])
 for mode in modes:
  count=0
  for f,k,r in order():
   tag='-'.join(('grid',mode,f,k,r))
   d=D/'windows'/tag
   if (D/'windows'/('redo-'+tag)/'saved.json').exists():d=D/'windows'/('redo-'+tag)
   if not (d/'saved.json').exists():continue
   a=[json.loads(t) for t in (d/'states').read_text().splitlines()]
   s={t['step']:t for t in a}
   sk=json.loads((d/'saved.json').read_text())['items'][-1]['sketch']
   dims=[c for c in sk['constraints'] if 'value' in c]
   def check(b,label):
    if not b:problems[label].append(tag)
   check(len(dims)==1,'count')
   if len(dims)!=1:continue
   c=dims[0];kind=c['type'];v=c['value'];actual=geometry(sk,c)
   count+=1
   unchanged=mode in ['plain','escape','reject']
   init=36.869898 if k=='angle' else spec[k][-1]
   expected=init if unchanged else 40 if k=='across' else 12
   check(kind==spec[k][2],'kind')
   check(abs(v-expected)<1e-9 if unchanged else v==expected,'file')
   check(abs(actual-v)<1e-6,'geometry')
   for t in a:rows.writerow([tag,kind,v,actual]+[t.get(a) for a in ['step','bar','pick','focus','value','sel','size']])
   ask=s.get('placed',s.get('typed'))
   check('Type its value and press Return, or Escape to keep' in ask['bar'],'ask words')
   check(ask['pick'] and '\n' not in ask['pick'] and ((ask['pick']=='Angle 1 = 36.87°' and ask['bar'].startswith('Angle 1 = 36.869898°. Type its value')) if k=='angle' else ask['bar'].startswith(ask['pick']+'.')),'selection')
   check(ask['focus']=='Value','focus')
   if 'typed' in s:
    check(s['typed']['size']==s['typed']['value'],'draft')
   if mode=='reject':
    check(s['ReturnKey']['size']=='abc','refused mirror')
   check(a[-1]['size']=='','size after save')
   if mode!='fast':
    check(ask['sel']=='0..'+str(len(ask['value'])),'range')
    check(abs(float(ask['value'])-init)<1e-9,'init')
   if mode in ['fast','size','tab']:
    out=s['Tab' if mode=='tab' else 'ReturnKey']
    check(out['focus']=='viewport' and out['value']==str(expected),'exit focus/value')
    check(out['bar'].startswith(out['pick']+'.'),'exit words')
   if mode=='reject':
    out=s['ReturnKey']
    check(out['value']=='abc' and out['sel']=='0..3' and out['focus']=='Value' and ' stays ' in out['bar'],'refused')
   if mode=='click':check(' = '+('Ø' if k=='across' else '')+str(expected) in s['clicked']['bar'],'click receipt')
   if mode=='save':check(' = '+('Ø' if k=='across' else '')+str(expected) in a[-1]['bar'],'save receipt')
   if mode=='escape':check('kept at' in s['kept']['bar'] and ('Dimension cancelled' if r=='T' else 'Picks cleared') in s['down']['bar'],'esc')
  print(mode,count)
 for k,v in problems.items():print(k,len(v),v[:6])
if __name__=='__main__':verify()
