from summary import *
a,b=[{tuple(r[:2]):r[2] for r in rows('sweep_'+side,'SW')} for side in ['before','after']]
s=(D/'genstock.rs').read_text().split('// MOVES')[0].rstrip().rstrip('}')
s+='\n// MOVES\n'
for (axis,x),t in b.items():
 if a.get((axis,x))==t:continue
 i,j=[(x,0),(0,x),(x,x)][int(axis)]
 s+=f'case("postM",{i}.,{j}.);\n'
(D/'genstock.rs').write_text(s+'}\n')
