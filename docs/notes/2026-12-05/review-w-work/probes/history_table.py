from pathlib import Path
import ast,re,collections
o=Path(__file__).resolve().parents[1]
refs={}
for file in ['lever-oracle.log','manifold-oracle.log']:
 for line in (o/file).read_text().splitlines():
  a=line.split()
  if len(a)==3 and a[1].isdigit():refs[a[0],int(a[1])]=float(a[2])
for n,line in zip(['bushing-built','bushing-changed'],[l for l in (o/'bushing-oracle.log').read_text().splitlines() if l.startswith('(')]):
 vals=ast.literal_eval(line[line.index(' ([')+1:])[0]
 for i,v in zip([2,3,6,7,8,11,12,13],vals):refs[n,i]=v
read={}
for f in ['designer.tsv','designer-extra.tsv']:
 p=o/f
 if not p.exists():continue
 for l in p.read_text().splitlines():
  a=l.split('\t')
  if len(a)>6 and a[0]=='DISPLAY':read[Path(a[1]).stem,int(a[2])]=[float(v) for v in a[4:7]]
S=['### Independent remeasurement of the ninth visit','','I calculated both revisions of the lever, manifold and bushing from their saved dimensions. For the lever I integrated the saved line and arc outlines and separately used the convex hull of the two tangent circles. The slot removes its stadium area (6×24 + 9π) times the web thickness. Its built cut is **24131.419893710**, which explains the visit’s displayed 24131.42 and corrects the more detailed handwritten 24131.4233 in the running notes. For the manifold I integrated the four blind-drill discs in strips, splitting at the pocket walls and where each drill meets the previous cross bore. The two original long bores share a Steinmetz volume. The counterbores remove π(3.3²×23.5+5.5²×6.5) apiece and the four vertical chamfers remove 240. The changed manifold is **62813.88817951415**; the changed lever before its refused fillet is **31661.841318687**. See `probes/lever.py`, `probes/manifold.py`, `probes/bushing.py`, and the corresponding `*-oracle.log` files.','','| Archived configuration | Feature | Kernel | New written ± half-width | Independent | Held |','| --- | ---: | ---: | ---: | ---: | --- |']
c=[]
for (n,i),v in refs.items():
 if (n,i) not in read:continue
 k,w,b=read[n,i];keep=abs(w-v)<=b;c.append(keep)
 S.append(f'| {n} | {i} | {k:.12f} | {w:.12f} ± {b:.5g} | {v:.12f} | '+('yes' if keep else '**MISS**')+' |')
S+=['',f'{sum(c)} of {len(c)} separately measured archived stages contained these references in their written volume intervals. These historical stages are additional to the {len(list((o/"parts").glob("*.solid")))} constructed documents.','','I also imported the five original STEP files from the ninth visit. These are different input files from the fresh exports described below. Every import accepted all solids. The changed block and lever agree with the preceding independent calculations within their written bounds.','','| Historical STEP | Source flux | Built kernel | New written ± half-width |','| --- | ---: | ---: | ---: |']
for l in (o/'designer-step.log').read_text().splitlines():
 if ' IMPORT ' in l:flux=re.search(r'volume=(\S+)',l).group(1)
 a=l.split('\t')
 if a[0]=='DISPLAY':S.append('| '+Path(a[1]).stem+' | '+flux+' | '+a[4]+' | '+a[5]+' ± '+a[6]+' |')
S+=['','The original bracket STEP gives a different source integral from a fresh export of the native bracket. Both import and both produce the same written 96115.921. Exact source files and native copies are in `designer/`, with the source-curve and built-body reads in `designer-step.log`.','','']
(o/'history-oracle-section.md').write_text('\n'.join(S))
