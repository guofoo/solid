import os
from pathlib import Path
p=Path(os.environ['O'])/'probes3';exec(compile((p/'real_window.py').read_text().split('arg=os.environ')[0],'controls','exec'))
for kind in ['fillet','chamfer']:
 field='size' if kind=='chamfer' else 'radius'
 row=item(2,kind.title()+' 1',**{kind:dict(source=1,edges=[],**{field:2.})})
 with opened('i3-every-'+kind,(block,row)) as w:
  w.press('Iso');w.select(row['name']);w.expect('mm, volume');w.press('Edges');w.expect('12 edges');w.click(w.at(128,-176));w.expect('other 11');w.press('Finish');w.expect('now has 11');saved=w.save();print('ALL',kind,len(saved['items'][-1][kind]['edges']),summary(w),flush=True)
row=item(2,'Fillet 1',fillet=dict(source=1,radius=2.,edges=[[0.,10.,15.]]));row['suppressed']=True
with opened('i3-suppressed',(block,row)) as w:
 w.press('Iso');w.press(re.search(r'button "(Fillet 1[^"]*)"',w.ui())[1]);w.press('Edges');print('SUPPRESSED',summary(w),'finish visible','button "Finish"' in w.ui(),flush=True)
