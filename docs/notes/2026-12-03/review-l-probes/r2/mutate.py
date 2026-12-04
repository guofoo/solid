import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/crates/model/src/document/'
M={
 'T2':('delete_plan.rs',"tree.extend(self.inputs_of(row).into_iter().map(|i| i.id));\n                    }","}"),
 'T9':('delete_plan.rs',"(item.position, item.rotation) = pose;","let _ = pose;"),
 'T11':('delete_plan.rs',"out.push((Reference::CylinderEnd, row));","let _ = row;"),
 'T13':('finish.rs',"if *target == Some(id) { *target = Some(survivor(slot)); }","{}"),
 'T14':('delete_plan.rs',"if name.faces.len() >= 2 {","if false {"),
 'T15':('deletion.rs',"if plan.asks() { return Err(refusal); }","return Err(refusal);"),
 'U3':('deletion.rs',"objects.push(match under.as_slice() {","objects.push(name.clone()); drop(match under.as_slice() {"),
 'U4':('delete_plan.rs',"below.extend(self.inputs_of(row).into_iter().map(|i| i.id));","below.extend(self.item(row).and_then(|i| i.stock_input()));"),
 'U9':('finish.rs',"if *target == Some(id) { *target = Some(survivor(slot)); }","if *target == Some(id) { *target = Some(source); }"),
 'L4':('finish.rs',"let (p, r) = compose_placements((m.position, m.rotation), (child.position, child.rotation));","let (p, r) = (child.position, child.rotation);"),
 'D4':('delete_plan.rs',"Self::Stock | Self::Tool |","Self::Stock |"),
 'O1':('finish.rs',"        child.rotation = r;","        child.rotation = [r[0], r[1] + 1., r[2]];"),
 'O2':('delete_plan.rs',"            out.push((kind, input));","            if kind != Reference::Seed { out.push((kind, input)); }"),
 'O3':('deletion.rs',"messages.push(format!(\"Deleted {}\", objects.join(\", \")));","messages.push(format!(\"Deleted {}\", objects[..objects.len().saturating_sub(1).max(if objects.len() > 1 { 1 } else { objects.len() })].join(\", \")));"),
}
f,a,b=M[sys.argv[1]]
s=open(root+f).read(); assert a in s,(sys.argv[1],a[:60]); open(root+f,'w').write(s.replace(a,b,1))
