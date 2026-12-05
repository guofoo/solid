from pathlib import Path
import json
r=Path(__file__).resolve().parents[1];base=r/'parts'
extra=[]
for pair in ['line-circle','line-arc','arc-arc','arc-circle','circle-circle']:
 for mode in ['point_on','coincident','midpoint']:
  doc=json.loads((base/f'{pair}-{mode}.solid').read_text());s=doc['items'][0]['sketch'];rels=s['constraints'];assert not any(t['type']=='tangent' for t in rels);k=s['next_ids'][2];s['next_ids'][2]=k+1;rels.append({'id':k,'type':'tangent','a':1,'b':2})
  name=f'stored-{pair}-{mode}.solid';(base/name).write_text(json.dumps(doc,indent=2)+'\n');extra.append(name)
extra.append('window-main-plain.solid')
assert (base/extra[-1]).exists()
(base/'additional').write_text('\n'.join(extra)+'\n');orig=(base/'files').read_text().splitlines();(base/'files').write_text('\n'.join(dict.fromkeys(orig+extra))+'\n')

