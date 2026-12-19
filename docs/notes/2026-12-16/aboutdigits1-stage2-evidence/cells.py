import re,os,pathlib,collections
p=pathlib.Path(os.environ['REPORT'])
red=collections.defaultdict(list)
for l in open(p/'red2.out'):
 z=l.strip().split()
 if len(z)<2 or not re.match(r'^(F[12]|R[12]|B|carry[FR])[A-Z]',z[0]):continue
 if z[1] in ['X','Y','Z','V','M','A','Cx','Cy','Cz']:red[z[0]].append(z[1])
 elif z[1]=='carry':red[z[0]].append('i'+z[2])
 elif z[1]=='bare':red[z[0]].append('bare')
 elif z[1]=='accepted':red[z[0]].append('H')
 elif z[1]=='missing':red[z[0]].append('noA')
def flags(s):
 return ' '.join(red[s]) or '–'
for op in 'Stock Fillet Chamfer Shell Hole Cut Pattern Mirror Pair Trio Side Bottom Square'.split():
 print('|'+op+'|'+'|'.join(flags(s+op) if s=='F1' or op not in ['Side','Bottom','Square'] else '' for s in ['F1','F2','R1','R2'])+'|')
for op in 'Fillet Chamfer Side Shell Pair Trio'.split():
 print('B'+op,flags('B'+op))
for op in 'Pattern Mirror Cut Hole Union Chamfer'.split():
 print('|'+op+'|'+'|'.join(flags('carry'+s+op) for s in ['F','R'])+'|')
print(collections.Counter(z for r in red.values() for z in r))
print('rows',collections.Counter(k[:1] for k in red if red[k]))
for f in ['red2','test2']:
 lines=(p/(f+'.out')).read_text().splitlines()
 print(f,collections.Counter(l.split()[1][:1] for l in lines if l.startswith('ROW ')))
 print([l.split()[1] for l in lines if l.startswith('REFUSED')])
