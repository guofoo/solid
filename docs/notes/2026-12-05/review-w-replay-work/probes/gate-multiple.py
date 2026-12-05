from pathlib import Path
r=Path(__file__).resolve().parents[1];src=(r/'probes/actual.py').read_text()
exec(compile(src[:src.index("mode=sys.argv[1]")],__file__,'exec'))
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if s.startswith('samples/handle-and-funnel.solid | '):
  p,name,*_=s.split(' | ');label,ident=name.rsplit(' #',1);panel(Path(p),label,'handle-and-funnel-'+ident)
