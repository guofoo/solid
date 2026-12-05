"""Recreate the 12 resized legacy documents without changing either corpus manifest."""
from pathlib import Path
import json
r=Path(__file__).resolve().parents[1];d=r/'parts'
for k,p in enumerate(sorted(d.glob('stored-*.solid'))[:12]):
    j=json.loads(p.read_bytes());s=j['items'][0]['sketch'];scale=1.25+k/32
    for row in s['points']: row['at']=[13.5+scale*row['at'][0],-8.25+scale*row['at'][1]]
    for c in s['curves']:
        if 'radius' in c:c['radius']*=scale
    for it in j['items']:
        if 'extrude' in it:it['extrude']['height']=4+k*.75
    (d/('sized-'+p.name)).write_text(json.dumps(j))
