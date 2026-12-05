from pathlib import Path
import json
r=Path(__file__).resolve().parents[1];a=json.loads((r/'tubes/tube-0.00022.solid').read_text());dx=.234567*.00022;a['items'][1]['position'][0]=dx;n='mixed-centre';p=r/'tubes'/(n+'.solid');p.write_text(json.dumps(a,indent=2));row=json.loads((r/'tubes.json').read_text())['tube-0.00022'];row['x']=-dx*(20-.00022)**2/(.00022*(40-.00022));(r/'mixed.json').write_text(json.dumps(row));(r/'mixed.list').write_text('T/'+n+'\t'+str(p)+'\t-\t'+str(row['v'])+'\n')
