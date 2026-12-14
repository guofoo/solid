import os,csv,re,collections,math
from pathlib import Path
r=Path(os.environ['R'])
def save(name,head,rows):
 with (r/(name+'.tsv')).open('w') as f:
  o=csv.writer(f,delimiter='\t',lineterminator='\n');o.writerow(head.split());o.writerows(rows)
def read(name):
 for line in (r/(name+'.txt')).read_text().splitlines():
  yield line.split('\t')
main={};extra={};again={};hint=[];short={}
for a in read('probe7'):
 if a[0]=='HINT':hint.append(a[1:]);continue
 if a[0] not in ['CELL','ROOM','BREAKS','SPACE','EARLY']:continue
 typ,case,event,w=a[:4]; k=(case,event,int(w))
 if typ=='CELL':
  assert len(a)==18
  if k in main:again[k]=a[4:]
  else:main[k]=a[4:]
 else:extra.setdefault(k,{}).setdefault(typ,a[4:])
assert all(main[k]==v for k,v in again.items())
print('probe',len(main),len(again))
save('hints','name window text_pt allocated_pt text',hint)
bars={};drags=[];starts=[];gone=[]
for fn in ['first','drag','windows','windows2']:
 for a in read(fn):
  if ' start ' in a[0]:starts.append(a[0].split()[-1])
  if 'pgrep confirmed gone' in a[0]:gone.append(a[0].split()[-1])
  if a[0]=='mouse' or a[0].startswith('mouse '):event=a[0].split()
  if a[0]!='BAR':continue
  _,tag,_,cv,status,note,tip=a
  def label(t):
   if t.startswith('--'):return ('',0,0,0)
   m=re.search(r'static_text "(.*)" (?:offscreen|([0-9]+),[0-9]+ ([0-9]+)x([0-9]+))',t)
   return (m[1],*[int(v or 0) for v in m.groups()[1:]])
  st,x,box,height=label(status);nt,rx,rw,rh=label(note)
  bars[tag]=(round(height/19.2),st,nt,box,rw,cv)
  if re.match(r'^(locked|value|label|point)-\d+-(down|move|up)$',tag):
   drags.append([tag,*event[1:4],cv,height,round(height/19.2),st,nt,tip])
print('window starts/quit',len(starts),len(gone), starts==gone,'bars',len(bars))
assert starts==gone
for key in ['point','locked','value','label']:
 print(key,[x[6] for x in drags if x[0].startswith(key)])
save('drags','frame event x y canvas height lines status readout hint',drags)
save('remote','frame lines status_label readout_label status_visible_pt readout_visible_pt canvas',[[k,*v] for k,v in bars.items()])
table=[];controls=[];matrix={};scores=[]
for k,a in sorted(main.items()):
 c,route,w=k
 sw,box,n,normal,left,natural,x,area,hint,said,status,ideal,note,prefix=a
 sw,box,left,natural,x,area=map(float,(sw,box,left,natural,x,area));n=int(n);normal=int(normal)
 j=extra[k]
 lines=j.get('BREAKS',[0,0,''])
 assert int(lines[0])==int(lines[1])==n
 if c in ('start','exit','empty'):
  controls.append([*k,n,lines[-1],hint,note]);continue
 if c in ('cross','retrace'):continue
 assert note and hint=='false'
 observed=not (route=='finish' and c.startswith('face'))
 tag=c+'-'+str(w)
 if observed:
  count,st,nt,vw,rw,_=bars[tag]
  if (count,st,nt)!=(n,status,note):raise ValueError(k)
  if w==640:assert bars[tag]==bars[c+'-back']
  assert abs(rw-min(w-x,area))<1.1,(k,rw,x,area)
 else:
  vw=round(max(0,sw-3));rw=round(min(w-x,area))
 last,rows=j['ROOM'];least,dot=map(float,j['SPACE'])
 net=w-19-float(last)-4-6
 cut=prefix!=note
 loss='missing' if not n else 'short' if status!=ideal else 'wrapped' if n>normal else 'same'
 if cut:
  edge='number' if prefix[-1:].isdigit() and note[len(prefix)].isdigit() else 'word' if prefix[-1:].isalnum() and note[len(prefix)].isalnum() else 'between'
 else:edge='whole'
 scores.append((c,route,w,loss,edge,n,normal,net>=natural,net>=least,net>=dot,natural<=w-22,observed,net,ideal!=said))
 table.append([*k,rows,n,normal,loss,edge,sw,vw,left,natural,area,rw,last,round(net,2),said,lines[-1],ideal,note,prefix,note[len(prefix):],tag if observed else 'before face answer'])
 m=matrix.setdefault((c,route),[round(area,2)])
 m.append((str(n)+('✂' if loss=='short' else '')+('/'+str(normal)))+' '+str(rw)+(' '+('“'+prefix[-8:].strip()+'”') if cut else ''))
save('cells','part event width notices lines full_width_lines status_result readout_result status_layout_pt status_visible_pt status_natural_pt readout_natural_pt readout_box_pt readout_visible_pt last_row_pt residual_pt whole_status visible_status_with_line_breaks full_width_status whole_readout complete_advances clipped_tail frame',table)
save('controls','phase event width lines status_with_line_breaks hint_visible readout',controls)
for sub in [None,'finish','reply','remote']:
 for width in [640,900,1320,None]:
  g=[s for s in scores if (sub==None or s[1]==sub or (sub=='remote' and s[11])) and (width==None or s[2]==width)]
  print(sub,width,len(g),*[sum(x[i]==v for x in g) for i,vals in [(3,['missing','short','wrapped','same']),(4,['number','word','between','whole']),(5,[0,1,2,3]),(6,[1,2,3])] for v in vals],*[sum(x[i] for x in g) for i in [7,8,9,10,13]])
print('no word',[(v[0],v[1],v[2],round(v[12],1)) for v in scores if not v[8]])
print('changes at 640',[(t[0],t[1]) for t in scores if t[2]==640 and t[11] and bars[t[0]+'-640']!=bars[t[0]+'-back']])
print('two row tradeoff',sum(v[6]==3 and v[13]==False for v in scores),'three and own',sum(v[6]==3 and v[10] for v in scores),'no room and spare row',sum(v[6]<3 and not v[8] for v in scores))
print('controls',len(controls),len([x for x in controls if x[0]=='exit' and x[-1]]))
for v in table:
 if v[0]=='rect': print('rect',v[2],v[15],v[-3][-22:])
with (r/'matrix.md').open('w') as f:
 print('| Part | Status | Box pt | 640 | 900 | 1320 |\n|---|---|---:|---|---|---|',file=f)
 for (c,route),m in matrix.items():
  print('| '+' | '.join(map(str,[c,route,*m]))+' |',file=f)
