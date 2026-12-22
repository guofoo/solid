from pathlib import Path
import sys,re,subprocess
# Independent source check of the only file affected by the walls take-out.
name='app/src/mass_properties/about/walls.rs'
def source(rev):return subprocess.check_output(['git','show',rev+':'+name]).decode()
new=source('HEAD')
assert new==source('40d617b9')
old=source('3b2af466')
assert old.split('let shown = BodyMeasures::from_mesh')[-1].count('centre.shown()')==2
guard=Path('app/src/tests/seam.rs').read_text().split('fn every_bounded_writer_has_a_digit_table()')[1]
assert '".shown("' in guard and name not in guard
code=old if sys.argv[1]=='removed' else new
fn=''
sites=[]
for i,s in enumerate(code.splitlines(),1):
 s=s.split('//')[0]
 if 'fn ' in s: fn=s.split('fn ')[-1].split('(')[0]
 for token in ['measure_text(', 'fields::edge_length(', '.readable(', 'rounded_within(', '.shown(', 'show_within(']:
  sites += [(name,i,fn,token)]*''.join(s.split()).count(token)
print(sites)
assert not sites,'unlisted bounded writer in walls.rs'
