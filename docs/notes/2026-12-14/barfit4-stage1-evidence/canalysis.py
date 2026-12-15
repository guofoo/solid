from measures import *
rows=[f'Fillet {n} failed. The edge is no longer at the stored point. Pick it again. Showing Box {n}' for n in [2,3,4]]
def source(tag):
 for prefix,src in [('save','save_hand::Receipt::words + file_commands'),('askPlane','planes'),('ask','commands/picking::prompt or tool entry'),('prompt','commands/picking::prompt'),('pick','selection/words + feature_pick_message'),('rename','fields::apply_field'),('longselect','selection/words'),('row','picks::pick_item + features::finished_sketch'),('finish','features::finished_sketch'),('created','finish::finish_modifier or unsaid_run'),('edges','edge_edit'),('cancel','edge_edit'),('redo','picks::history_status'),('undo','picks::history_status')]:
  if tag.startswith(prefix):return src
 raise AssertionError(tag)
def first(m,s,n):
 kept=m.fits(s,rows[:n])
 return 'F'+str(kept+2) if kept<n else '-'
def variants(s):
 m=re.search(r'^(?:Created |Redo creation of )((?:Fillet|Chamfer) \d+)\.',s)
 if m and s.count(m[1])>1:
  name=m[1]
  if 'Selected' in s:return [s.split('. Selected')[0]]
  simple=s.replace('. '+name+' runs','. It runs').replace('How far '+name+' runs','How far it runs')
  concise='Created '+name+'. '+('It continues along tangent edges from the pick: '+s.split(': ')[1] if ' in all' in s else 'Its extent along tangent edges is unknown on an approximate body')
  return [simple,concise]
 return []
def calculate():
 samples=[];whatif=[];live=[]
 with Metric() as m:
  for folder in ['long','plain','lug-Chamfer','lug-Fillet','branch-Chamfer','branch-Fillet']:
   d=windows/('C-'+folder)
   for p in sorted(d.glob('*-wide.txt')):
    tag=p.stem[:-5]
    snap=textat(d,tag)
    s=status(snap)
    if tag=='saveline':snap=textat(windows/'stable0',tag);s=status(snap)
    label=folder+'/'+tag
    if tag=='saveedges' and s==status(textat(d,'save')):continue
    if s.startswith('Saved ') and '.solid.' not in s and any(r['text'].startswith('Saved ') and '.solid.' not in r['text'] for r in samples):continue
    if any(r['text']==s for r in samples):continue
    adv,n,_=m.shape(s)
    samples.append(dict(label=label,chars=len(s),advance=round(adv,2),lines=n,nav=m.hint(s),one=first(m,s,1),three=first(m,s,3),twice='yes' if variants(s) else '-',actual_hint=node(snap,'1e0')[3],maker=source(tag),text=s))
    if variants(s):
     for key,v in zip(['current','once','rewrite'],[s]+variants(s)):
      whatif.append(dict(label=label,kind=key,chars=len(v),advance=round(m.shape(v)[0],2),lines=m.shape(v)[1],nav=m.hint(v),one=first(m,v,1),three=first(m,v,3),text=v))
    if folder in ('long','plain'):
     for k in [1,3]:
      dd=windows/('C-'+str(k)+('lng' if folder=='long' else 'fail'))
      if not (dd/(tag+'.txt')).exists():continue
      if folder=='long':dd=windows/('settle'+str(k))
      if folder=='plain' and tag in ['row','askFillet','saveline']:dd=windows/('stable'+str(k))
      tt=textat(dd,tag)
      act=status(tt)
      expected=s.replace('stable0' if tag=='saveline' else d.name,dd.name)
      kept=m.fits(expected,rows[:k])
      pred=join(expected,*rows[:kept],more if kept<k else '') if tag!='saveline' else expected
      live.append(dict(label=label,marks=k,evidence=dd.name+'/'+tag,model='same' if pred==act else 'different',observed=act,expected=pred))
 samples.sort(key=lambda r:-r['advance'])
 table('C',samples);table('C-once',whatif);table('C-replay',live)
 print('receipts',len(samples),'replay',len(live),Counter(r['model'] for r in live))
 for k in [20,len(samples)]:
  print(k,Counter((r['lines'],r['one'],r['three']) for r in samples[:k]),Counter('whole' if r['nav']==381 else 'partial' if r['nav'] else 'none' for r in samples[:k]))
 print('replay differences',[(v['label'],v['marks']) for v in live if v['model']!='same'])
if __name__=='__main__':calculate()
