from pathlib import Path
import re
r=Path(__file__).resolve().parents[1]
def get(n,build):
 p=r/'windows'/(build+'-corpus')/(n+'.txt')
 v=r/'windows'/(build+'-verified')/('W~'+n+'.txt')
 if v.exists():p=v
 if not p.exists():return 'pending'
 rows=re.findall(r'static_text "([^"]+)"',p.read_text())
 xs=[s for s in rows if 'mm, volume ' in s or 'mm, about ' in s or 'mm2, centre (' in s or s.startswith('Mass ') or 'removes no material' in s]
 return ' · '.join(s.split(' mm, ')[-1] for s in xs)
items=[('1','gone','ball-trim-pole'),('1a','gone','sphere-plane-z3'),('1b','gone','sphere-plane-x3'),('1c','gone','ball-trim-axial'),('1d','gone','ball-trim-transverse'),('1e','gone','ball-trim-oblique'),('2','gone','shallow-1e-07'),('3','gone','cross-near-axis'),('4','gone','million-radius-3.5'),('5','still there','boolean-3e-5'),('6','changed: inherited wrong area; new volume precision regression','same-pattern-1e-5'),('7','still there','step-near'),('7b','still there','wall-near-outside'),('8','still there','decision-0.01'),('9','still there','arc-sweep')]
with (r/'nine.tsv').open('w') as f:
 for num,status,name in items:print(num,status,name,get(name,'head'),get(name,'main'),sep='\t',file=f)
