from measures import *
def analyze():
 cells=[];panels=[];pats=[]
 with Metric() as m:
  for d in sorted(windows.glob('A-*')):
   doc=d.name[2:]
   marks=json.loads((d/'marks.json').read_text())
   names=[k.split(' (')[0] for k in marks]
   def panel(t,j):
    return node(t,'194' if ('failed' in marks[j] or 'waiting' in marks[j]) else '135')
   for wd in [760,1000,1320]:
    labels=[textat(d,'select'+str(j)+'-'+str(wd)) for j in range(len(names))]
    detail=[panel(t,j)[0].rstrip('.') for j,t in enumerate(labels)]
    health={}
    for j,name in enumerate(names):
     val,x,y,b,h=panel(labels[j],j)
     assert val and val==panel(textat(d,'again'+str(j)+'-'+str(wd)),j)[0]
     assert val==panel(textat(d,'select'+str(j)+'-1320'),j)[0]
     if 'Pattern' in name:
      k=int(re.search('of (\\d+)',val)[1])
      assert [int(a) for a in re.findall('Copy (\\d+) lands',val)]==list(range(3,k+1))
     panels.append(dict(document=doc,width=wd,row=name,caption=marks[j],panel=val,position=f'{x},{y}',bounds=f'{b}x{h}',scroll='yes' if y+h>=779 else 'no',bar=status(labels[j])))
     if 'waiting' in marks[j] or 'Hole' in name:continue
     if doc=='lost':word='Sketch 3 failed. 1 feature waits for it'
     elif doc=='c1':word=name+' failed. '+detail[j].split('. Type a smaller')[0]+'. Showing Extrude 1'
     elif 'failed' in marks[j]:word=name+' failed. The edge is no longer at the stored point. Pick it again. Showing Box '+name[-1]
     else:word=name+': '+detail[j]
     health[name]=word
    for f in sorted(d.glob('*-'+str(wd)+'.txt')):
     action=f.stem.split('-')[0];t=f.read_text()
     s=status(t)
     match=re.match('(select|again|fit)([0-9]+)',action)
     j=int(match[2]) if match else None
     selected=names[j] if match else ('sketch open' if action=='editing' else ('unmarked' if action=='clean' else 'none'))
     if match:assert panel(t,j)[0].rstrip('.')==detail[j]
     focus=match and match[1]!='fit'
     if action=='editing':pieces=[];receipt=s
     else:
      order=[n for n in health if not (focus and n==selected)]
      pieces=[(n,health[n]) for n in order[:3]]
      if len(order)>3:pieces.append((order[3],'1 more row has a notice'))
      if focus:pieces.insert(0,(selected,detail[j]))
      receipt=s.split('. ')[0]
     candidates=[join(receipt,*[v for _,v in pieces[:q]],more if q<len(pieces) else '') for q in range(len(pieces)+1)]
     q=next((q for q,v in enumerate(candidates) if v.rstrip('.')==s.rstrip('.')),None)
     if q==None:print('error',doc,action,wd,s[:78],candidates[-1][:76]);continue
     left=[n for n,v in pieces[q:]]
     cat=('all' if len(left)==1 else 'some') if selected in left else ('other' if left else '-')
     unmarked=[n for n in left if '(' not in marks[names.index(n)]]
     changes=[n for n in left if status(labels[names.index(n)])!=s]
     recover=[n for n in left if detail[names.index(n)] in status(labels[names.index(n)])]
     cells.append(dict(doc=doc,width=wd,action=action,selection=selected,kind=cat,omitted=', '.join(left),no_caption_mark=', '.join(unmarked),changes_when_picked=', '.join(changes),back_on_bar=', '.join(recover),panel_when_picked=', '.join(n+(' (scroll)' if doc=='P50' else '') for n in left),bar=s))
  for d in [windows/('A-P'+str(k)) for k in [3,6,12,50]]+[windows/('off'+str(k)) for k in [6,12,50]]:
   t=textat(d,'select' if 'off' in d.name else 'select0-760');note=node(t,'135')[0].rstrip('.');k=int(note.split()[2])
   assert [int(a) for a in re.findall('Copy (\\d+) lands',note)]==list(range(3,k+1))
   pats.append(dict(count=k,misses=k-2,chars=len(note),chars_named=len(note)+len('Linear Pattern 1: '),**{f'lines{w}':m.shape(note,w)[1] for w in [760,1000,1320]},**{f'countReceipt{w}':m.shape(f'Count {k}. Linear Pattern 1: '+note,w)[1] for w in [760,1000,1320]},notice=note))
 table('A',cells);table('panels',panels);table('patterns',pats)
 print(len(panels),'panels',len(cells),'cells',Counter((r['width'],r['kind']) for r in cells))
 print('total',Counter(r['kind'] for r in cells),'unmarked',sum(bool(r['no_caption_mark']) for r in cells))
 for doc in sorted(set(r['doc'] for r in cells)):
  subset=[r for r in cells if r['doc']==doc]
  print(doc,len(subset),Counter(r['kind'] for r in subset),','.join(r['action']+'@'+str(r['width']) for r in subset if r['kind'] in ('all','some')))
 for col in ['omitted','changes_when_picked','back_on_bar','no_caption_mark']:
  print(col,sum(len(r[col].split(', ')) for r in cells if r[col]))
if __name__=='__main__':analyze()
