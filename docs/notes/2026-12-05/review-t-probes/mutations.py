from pathlib import Path
import subprocess,os,sys
out=Path(__file__).resolve().parents[1]
src=out/'faults'
main=out/'main'
wt=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
trim=Path('crates/model/src/document/sketch/trim.rs')
rel=trim.with_suffix('')/'relations.rs'
hit=trim.with_name('intersections.rs')
solver=Path('crates/engine/src/sketch/solver.rs')
table=Path('crates/model/tests/trim_meetings/trim_table.rs')
def change(path,old,new):
    p=src/path;s=p.read_text();assert s.count(old)==1,(path,old);p.write_text(s.replace(old,new))
def fresh():
    for f in [trim,rel,hit,solver,table]: (src/f).write_bytes((wt/f).read_bytes())
def one(which):
    fresh()
    # Run every cell even when its propagated panic would abort the stock aggregator.
    change(table,'if let Err(why) = check(clicked, sides, cutter) {','if let Err(why) = std::panic::catch_unwind(|| check(clicked, sides, cutter)).unwrap_or_else(|_| Err("cell panicked".into())) {')
    if which=='touch':
        change(trim,'(true, true) => span.touch(other_span).into_iter().collect(),','(true, true) => Vec::new(),')
        change(hit,'self.support_crossings(other).into_iter().filter','let candidates=self.support_crossings(other); if candidates.len()==1 && !matches!((self,other),(Self::Line{..},Self::Line{..})) {return vec![];} candidates.into_iter().filter')
    elif which=='relations':
        change(rel,'let tangent = matches!(relation, Tangent(..));','if loops::uses_removed(relation,&HashSet::new(),&HashSet::from([id])) { continue; }\n            let tangent = matches!(relation, Tangent(..));')
    elif which=='historical-drivers':
        change(rel,'let tangent = matches!(relation, Tangent(..));','if matches!(relation,Tangent(a,b) if a==id || b==id) || matches!(relation,Diameter(c,_) if c==id) {continue;}\n            let tangent = matches!(relation, Tangent(..));')
    elif which=='tie':
        change(trim,'let live: HashSet<_>', '''// Detach the clicked curve's newly made ends, at the same coordinates.
        for &(t,oldp) in &boundary {
            if !circle && (t==0. || t==1.) { continue; }
            let newp=self.add_point(self.point(oldp)?,ids)?;
            for (cid,c) in &mut self.curves {
                let target_piece=*cid==id || (!labels_curves.contains(cid) && !neighbour_ids.contains(cid));
                if !target_piece { continue; }
                match c {
                    Curve::Line{a,b} | Curve::Arc{start:a,end:b,..} => {if *a==oldp {*a=newp;} if *b==oldp {*b=newp;}},
                    _=>{}
                }
            }
        }
        let live: HashSet<_>''')
        change(trim,'let mut old_points = HashSet::new();','let labels_curves: HashSet<_>=self.curves.iter().map(|c| c.0).collect(); let mut old_points = HashSet::new();')
        change(trim,'let [left, right] =','let neighbour_ids: HashSet<_>=self.curves.iter().map(|c| c.0).collect(); let [left, right] =')
    elif which=='solver':
        (src/solver).write_bytes((main/solver).read_bytes())
    else:raise ValueError(which)
    cmd=['cargo','test','--release','--offline','-p','solid-model','--no-fail-fast']
    for target in ['trim_meetings','sketch_more','part_references','exact_profiles']:cmd+=['--test',target]
    cmd+=['--','--test-threads=1']
    with (out/f'mutant-{which}.log').open('w') as log:
        res=subprocess.run(cmd,cwd=src,env=dict(os.environ,CARGO_BUILD_JOBS='6',CARGO_TARGET_DIR=str(src/'target')),stdout=log,stderr=subprocess.STDOUT)
        (out/f'mutant-{which}.status').write_text(str(res.returncode))
    print(which,res.returncode,flush=True)
try:
    for which in sys.argv[1:]:one(which)
finally:fresh()

