from pathlib import Path
import json
o=Path(__file__).resolve().parents[1];old=o.parent
def save(n,rs):(o/(n+'.list')).write_text(''.join('\t'.join(map(str,r))+'\n' for r in rs))
truth=json.loads((old/'truth.json').read_text());save('corpus',[('W/'+p.stem,p,'-',truth.get(p.stem,{}).get('vol','NaN')) for p in sorted((old/'parts').glob('*.solid'))])
rs=[]
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if s and not s.startswith('#'):
  p,id,*_=s.split(' | ');rs.append(('G/'+p,Path(p).resolve(),id.rsplit('#',1)[1],'NaN'))
save('gate',rs)
