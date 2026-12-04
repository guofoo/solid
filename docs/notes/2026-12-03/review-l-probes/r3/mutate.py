import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/'
M={
 'K1':[('app/src/finish.rs',"Ok(checked) => (kept_names(&pending.names, checked.picks), None),","Ok(checked) => (checked.picks, None),")],
 'K2':[('app/src/finish.rs',"            let picks = kept_names(&pending.names, picks);\n","")],
 'K3':[('app/src/finish.rs',"Some(checked) => (Some(checked.mesh), kept_names(&pending.names, checked.picks)),","Some(checked) => (Some(checked.mesh), checked.picks),")],
 'C':[('app/src/edge_edit.rs',".filter(|b| b.current && self.failure_text(edges.input).is_none())",".filter(|b| self.failure_text(edges.input).is_none())"),
      ('app/src/edge_edit.rs',"self.bodies.get(&hit.body).filter(|b| b.current).map(","self.bodies.get(&hit.body).map(")],
 'Cclick':[('app/src/edge_edit.rs',"self.bodies.get(&hit.body).filter(|b| b.current).map(","self.bodies.get(&hit.body).map(")],
 'S':[('crates/engine/src/edge_set.rs',"    matches!((a, b), (Some(a), Some(b)) if a.faces == b.faces && a.ends == b.ends)","    let _ = (a, b); false")],
}
for f,a,b in M[sys.argv[1]]:
    s=open(root+f).read(); assert a in s,(f,a); open(root+f,'w').write(s.replace(a,b,1))
