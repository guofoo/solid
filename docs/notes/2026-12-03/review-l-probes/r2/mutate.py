import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/'
M={
 'M1a':[('app/src/edge_edit.rs',"        if !mesh.exact { return edges.checking_click(); }\n","")],
 'M1b':[('app/src/edge_edit.rs',"        if !mesh.exact { return edges.checking_click(); }\n",""),
        ('crates/engine/src/edge_set.rs',"            if !self.exact { return StoredEdge::Unchecked; }","            if !self.exact { return at_point(p).map_or(StoredEdge::Unchecked, |(e, at)| StoredEdge::Found(e, at)); }")],
 'M2':[('app/src/edge_edit.rs',"            if edit.set().iter().any(|held| solid_engine::same_edge_name(held.name.as_ref(), slot.name.as_ref())) {","            if false && edit.set().iter().any(|held| solid_engine::same_edge_name(held.name.as_ref(), slot.name.as_ref())) {")],
 'M6':[('crates/engine/src/edge_set.rs',"            if !self.exact { return StoredEdge::Unchecked; }","            if !self.exact { return if names.get(slot).and_then(Option::as_ref).is_some() { StoredEdge::Lost } else { StoredEdge::Unchecked }; }")],
 'M14':[('app/src/finish.rs',"    (0..count).map(|i| answer.next().flatten().or_else(|| sent.get(i).cloned().flatten())).collect()","    let _ = (count, sent); answer.collect()")],
}
for f,a,b in M[sys.argv[1]]:
    s=open(root+f).read(); assert a in s,(f,a); open(root+f,'w').write(s.replace(a,b,1))
