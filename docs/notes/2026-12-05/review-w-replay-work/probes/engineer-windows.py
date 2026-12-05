from pathlib import Path
import json,os,sys,re
r=Path(__file__).resolve().parents[1];mode=sys.argv[1];d=r/'engineer-documents';d.mkdir(exist_ok=True)
lib=(r/'probes/actual.py').read_text().split("mode=sys.argv[1]")[0].replace("ready=not any('static_text \"checking exact geometry:' in ln for ln in s.splitlines())","ready='checking exact geometry' not in s.lower()").replace("or 'mm, volume ' in s or 'mm, about ' in s)","or 'mm, volume ' in s or ('mm, about ' in s and 'approximate:' in s.lower()))")
os.environ['W_SERIES']='-engineer';exec(compile(lib,__file__,'exec'))
parts=Path('docs/notes/2026-12-03/by-hand-8/parts')
for fname,entries in [('clamp-built',[5,10,11,12]),('clamp',[5,10,11,12]),('bracket',[7,14,9,12,13]),('sheave-built',[2,5,10,12,13,14])]:
 src=parts/(fname+'.solid');items=json.loads(src.read_text())['items']
 for id in entries:
  feat=next(i['name'] for i in items if i['id']==id);panel(src,feat,fname+'-'+str(id))
for width,height,dia in [(30,200,10),(300,1000,100)]:
 for spacing in [.001,.0005,.0002,.0001,.00003,.00001,.0000011,.000001]:
  src=r.parent/'parts/same-pattern-1e-5.solid';doc=json.loads(src.read_text());a,b,c=doc['items'];a['shape'].update(width=width,height=height,depth=width)
  b['hole'].update(diameter=dia);b['hole']['at']['point'][1]=height/2;c['pattern']['spacing']=spacing
  p=d/('N3-'+str(width)+'-'+str(spacing)+'.solid')
  if not p.exists():p.write_text(json.dumps(doc,indent=2))
  panel(p,None,p.stem)
