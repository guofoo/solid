from pathlib import Path
import os,subprocess
r=Path(__file__).resolve().parents[1]
base=r/'mut'
p=base/'crates/model/tests/trim_meetings/review_t.rs'
q=base/'crates/model/src/document/sketch/trim.rs'
s=p.read_text();t=q.read_text()
start=s.index('#[test]\nfn the_receipt_names_a_row_or_ring')
end=s.index('/// Finding 12:',start)
items=s[start:end]
more='\n'.join(items.replace('the_receipt_names_a_row_or_ring_the_cut_ends',f'expanded_{typ}_{who}').replace('in [false, true]',f'in [{ring}]').replace('in [true, false]',f'in [{source}]') for typ,ring in [('row','false'),('ring','true')] for who,source in [('source','true'),('copy','false')])
body=s[s.index('#[test]\nfn a_later_cut_takes'):s.index('/// Ruling A(b)')]
first,second=body.split('    // A sloping line')
more+=first.replace('a_later_cut_takes_nothing_from_a_surviving_piece','expanded_diameter')+'}\n#[test]\nfn expanded_parallel(){\n    // A sloping line'+second
try:
 p.write_text(s+more)
 for typ,old,new,trials in [('pattern','for line in ended {','for line in ended.into_iter().take(0) {',['expanded_row','expanded_ring']),('handon','self.hand_on(id, old, &name, reasons);','let _=&name;',['expanded_diameter','expanded_parallel'])]:
  assert t.count(old)==1;q.write_text(t.replace(old,new))
  with (r/'logs'/('more-mut-'+typ+'.log')).open('w') as log:
   for trial in trials:
    res=subprocess.run(['cargo','test','--release','--offline','-p','solid-model','--test','trim_meetings',trial],cwd=base,env=dict(os.environ,CARGO_BUILD_JOBS='6'),stdout=log,stderr=log)
    print(typ,trial,res.returncode,flush=True)
  q.write_text(t)
finally:p.write_text(s);q.write_text(t)

