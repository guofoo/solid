from pathlib import Path
import sys,os
r=Path(__file__).resolve().parents[1];which=sys.argv[1];os.environ['W_SERIES']='-tubes'
src=(r/'probes/actual.py').read_text().split("mode=sys.argv[1]")[0].replace("ready=not any('static_text \"checking exact geometry:' in ln for ln in s.splitlines())","ready='checking exact geometry' not in s.lower()").replace("or 'mm, volume ' in s or 'mm, about ' in s)","or 'mm, volume ' in s or ('mm, about ' in s and 'approximate:' in s.lower()))")
exec(compile(src,__file__,'exec'))
for p in sorted((r/'tubes').glob('tube-*.solid')):panel(p,None,p.stem)
