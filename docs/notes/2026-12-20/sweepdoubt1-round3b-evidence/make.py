from pathlib import Path as P
import os,csv,math
w=P(os.environ['W']);d=P(os.environ['D'])
if not P('mp').exists():P('mp').symlink_to((w/'../mp').resolve(),target_is_directory=True)
P('src').mkdir(exist_ok=True)
P('Cargo.toml').write_text('''[package]
name="sweep8b"
version="0.1.0"
edition="2021"
[dependencies]
solid-engine={path="tree/crates/engine"}
'''+(w/'Cargo.toml').read_text().split('# Makepad carries')[1].split('[profile.dev]')[0].split('resolves from crates.io.')[-1].replace('../mp','mp'))
def scale(x):
 r=float(x['r']);s=r*float(x['size']);size=float(x['f'])/min(s,(r-.625*s)*math.radians(float(x['deg'])))
 return round(size,2)
rows=[x for x in csv.DictReader(open(d/'round3_finish.tsv'),delimiter='\t') if x['form']=='0'and x['route']=='new']
bad=[x for x in rows if any(int(x[q+t+'_out'])for q in 'vac'for t in ['estimate','step'])]
same=[x for x in rows if x not in bad and x['same']=='true']
controls=[]
for op in ('fillet','chamfer'):
 for p in ['round','square','in','out','tube']:
  for s in [.05,.12]:
   g='chain'if p in ('round','square')and s==.12 else 'single'
   controls.append(next(x for x in rows if x not in bad and x['group']==g and x['type']==op and x['shape']==p and x['same']=='false' and not x['missing'] and scale(x)==s))
assert (len(bad),len(same),len(controls))==(29,1,20)
z=bad+same+controls
with open('selection.tsv','w')as f:
 wr=csv.DictWriter(f,fieldnames=list(z[0])+['scale','cohort'],delimiter='\t');wr.writeheader()
 for x in z:wr.writerow(dict(**x,scale=scale(x),cohort=('stock miss' if x['same']=='true'else 'partial miss') if x in bad else 'stock pass'if x in same else x['type']+' control'))
src=(d/'src/bin/finalmix8.rs').read_text().split(' for (i,k) in (1..=45)')[0]
src=src.replace('span:usize|','span:usize,scale:f64,kind:&str|').replace('for scale in [0.05,0.12]{','{').replace('for kind in ["chamfer","fillet"]{','{').replace('let mut m=match','let m=match')
for x in z:src+=' run("{group}",{deg},{r}.,"{shape}",{size},{span},'.format(**x)+str(scale(x))+',"'+x['type']+'");\n'
P('src/main.rs').write_text(src+'}\n')
