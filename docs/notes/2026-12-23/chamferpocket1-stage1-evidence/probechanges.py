import os
d=os.environ['D']
p=d+'/probe.rs'
s=open(p).read().replace('mode=="class"||mode=="front"','mode=="class"||mode=="front"||mode=="below"').replace('else{&[0.,0.001,0.1,1.][..]}','else if mode=="below"{if case=="rib"{&[-1.1][..]}else{&[-0.1][..]}}else{&[0.,0.001,0.1,1.][..]}')
s=s.replace('for file in include_str!("parts.txt").lines(){','''let files=std::fs::read_to_string(format!("{}/{}",std::env::var("D").unwrap(),if std::env::args().nth(1).unwrap()=="bench"{"bench.txt"}else{"parts.txt"})).unwrap();
 for file in files.lines(){''')
open(p,'w').write(s)
