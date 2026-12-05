import re,sys
# Print diff hunks whose -/+ lines do not match after normalising the accessor spelling.
def norm(l):
    l=re.sub(r'\.set_input_rows\((.*)\);',r'.selection=\1;',l)
    l=re.sub(r'\.set_input_parts\((.*)\);',r'.picks=\1;',l)
    l=re.sub(r'\.inputs(_mut)?\(\)\.rows(_mut)?\(\)','.SEL',l)
    l=re.sub(r'\.inputs(_mut)?\(\)\.parts(_mut)?\(\)','.PK',l)
    l=re.sub(r'\.inputs(_mut)?\(\)\.heading_ids(_mut)?\(\)','.HD',l)
    l=re.sub(r'\.inputs(_mut)?\(\)\.subpart_owners(_mut)?\(\)','.PO',l)
    l=re.sub(r'\.selection\b(?!_)','.SEL',l)
    l=re.sub(r'\.picks\b','.PK',l)
    l=re.sub(r'\.headings\b','.HD',l)
    l=re.sub(r'\.part_owners\b','.PO',l)
    l=l.replace('.as_slice()','').replace('[..]','').replace('&','').replace('.to_vec()','.clone()')
    return re.sub(r'\s+','',l)
cur=None;minus=[];plus=[];hunk=[];out=[]
def flush():
    global minus,plus,hunk
    if minus or plus:
        a=[norm(x) for x in minus]; b=[norm(x) for x in plus]
        if a!=b: out.append((cur,''.join(hunk)))
    minus=[];plus=[];hunk=[]
for line in open(sys.argv[1]):
    if line.startswith('diff --git'): flush(); cur=line.split()[-1]; continue
    if line.startswith('@@'): flush(); hunk=[line]; continue
    if line.startswith('---') or line.startswith('+++'): continue
    hunk.append(line)
    if line.startswith('-'): minus.append(line[1:])
    elif line.startswith('+'): plus.append(line[1:])
flush()
for f,h in out: print('=====',f); print(h)
