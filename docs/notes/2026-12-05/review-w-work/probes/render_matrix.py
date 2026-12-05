from matrix import *
from collections import Counter
from pathlib import Path
import re
def fmt(x):return '—' if x is None else format(x,'.16g')
def bounds(x):return '—' if x is None else format(x,'.5g')
def res(v,w,e):
 return '—' if w is None else 'yes' if check(v,w,e) else '**MISS**'
def label(n,i=0):
 return '['+n+(' #'+str(i) if n=='two-roots' else '')+'](parts/'+n+'.solid)'
def win(n,mode='head'):
 p=o/'windows'/mode/(n+'.ui')
 if not p.exists():return ''
 lines=p.read_text().splitlines();v=next((re.search(r'mm, (.*?) mm3',s).group(1) for s in lines if re.search(r'mm, (.*?) mm3',s)), '')
 return v
def group(n):
 if n.startswith('replay'):return 0
 if n.startswith(('cone-cross-', 'cone-apex-','conical-tool-cross')):return 1
 if n in ('cone-bore','frustum-bore','ball-bore','sphere-revolved-bore','torus-bore','primitive-torus-bore','torus-revolved-arcs','torus-arcs-bore','conical-tool','cross-block','breakout','grazing','tangent'):return 1
 if n in ('all-corner','round-rim-fillet','round-rim-chamfer','two-radii-chain','trihedral-ball-patch','fillet-with-bore','fillet-axial-bore','shelled-fillet','draft-pocket','rib','quarter-thin','quarter-1mm'):return 2
 if any(n.startswith(a) for a in ('arc-sweep','circle-square','ph-spline','nurbs-loft')):return 3
 if n in ['placed-zero','placed-million','tiny','hundred-metres','two-roots','parted'] or any(n.startswith(a) for a in ['translate-case','million-radius']):return 4
 if any(n.startswith(a) for a in ['mirror','pattern','import-']):return 5
 return 6
def render():
 counts=Counter();rawcounts=Counter()
 S=['## 2. Real documents beyond the author’s choices','',
 'Each linked file opens as a part. K is the accepted kernel volume for an exact body and the plain triangle volume for a faceted body. M ± e is the new integral before presentation. W ± e is the final display worker’s value with the document’s sketch allowance. A dash means that the route produced no exact integral or no body. Intervals were checked with the unrounded numbers. A matrix row is a part and feature ID, so the two independent roots count separately. Saved inputs with the same mathematical figure are separate configurations. The five replay rows count once here. A dash in the last column means I did not capture that root in a separate hidden-window reading. The gate fixtures and designer stage reads are separate populations.','']
 previous=-1
 labels=['Five replay controls','Drills, intersections and tangencies','Finishing, shell, draft, rib and revolve','Sweeps and lofts, including imported spline surfaces','Position, size and separate pieces','Imported and repeated bodies','Close geometry, trimmed faces, saddles and decision boundaries']
 cols=['| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |','| --- | ---: | ---: | ---: | ---: | --- | --- |']
 for n,i,x,k,w,b,v,m,r,why,f,d in sorted(data(),key=lambda l:(group(l[0]),l[0],l[1])):
  g=group(n)
  if g!=previous:S+=['### '+labels[g],'']+cols;previous=g
  mode='exact' if x else 'facets' if w is not None else 'refused'
  counts[mode,check(v,w,b)]+=1;rawcounts[check(v,m,r)]+=1
  S.append('| '+label(n,i)+(' (triangles)' if mode=='facets' else ' (refused)' if mode=='refused' else '')+' | '+fmt(k)+' | '+(fmt(m)+' ± '+bounds(r) if m is not None else '—')+' | '+(fmt(w)+' ± '+bounds(b) if w is not None else '—')+' | '+fmt(v)+' | '+res(v,m,r)+' / '+res(v,w,b)+' | '+((win(n) if n!='two-roots' or i==2 else '') or '—')+' |')
 totals='**'+str(sum(counts.values()))+' root configurations:** '+str(counts['exact',True])+' of '+str(counts['exact',True]+counts['exact',False])+' exact written volume bounds held. '+str(rawcounts[True])+' of '+str(rawcounts[True]+rawcounts[False])+' raw volume bounds contained their document reference. '+str(counts['facets',True])+' of '+str(counts['facets',True]+counts['facets',False])+' final approximate bounds held. '+str(counts['refused',None])+' roots were refused. Area and centroid checks are separate below.'
 S.insert(4,totals);S.insert(5,'')
 ss='\n'.join(S).replace('|\n###','|\n\n###')+'\n\n'
 (o/'matrix-section.md').write_text(ss)
 (o/'counts.txt').write_text(totals+'\n')
 lines=['| Part | Quantity | Kernel / triangles | Written | Written half-width | Independent | Held |','| --- | --- | ---: | ---: | ---: | ---: | --- |']
 for line in (o/'area-centre.tsv').read_text().splitlines():
  n,k,old,val,err,truth,holds=line.split('\t')
  lines+=['| '+label(n)+' | '+k+' | '+old+' | '+val+' | '+err+' | '+truth+' | '+('yes' if holds=='True' else '**MISS**')+' |']
 (o/'area-section.md').write_text('### Additional surface area and centre checks\n\n'+ '\n'.join(lines)+'\n\n')
 print(totals)
if __name__=='__main__':render()
