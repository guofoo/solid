from pathlib import Path
import os
o=Path(os.environ['O']);p=o/'probes/status_i.rs'
s=p.read_text().replace('app.document_changed(&mut cx);let seen=round(&mut app,&mut cx);','''app.document_changed(&mut cx);let mut seen=Vec::new();
    let deadline=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    loop{
        app.take_built(&mut cx);let s=app.ui.label(&cx,ids!(status)).text();let rows=app.s.tree_rows().into_iter().map(|r|r.name).collect();
        if seen.last()!=Some(&(s.clone(),rows.clone())){seen.push((s,rows));}
        if app.s.nested_builds.pending.is_empty() && app.s.root_builds.pending.is_empty() && app.s.history.receive.is_none() && app.s.history.parts.contains_key(&13){break;}
        assert!(std::time::Instant::now()<deadline,"waiting for last body history and worker replies");std::thread::yield_now();
    }''').replace('let rows=app.s.tree_rows().into_iter().map(|r|r.name).collect();','let rows:Vec<String>=app.s.tree_rows().into_iter().map(|r|r.name).collect();')
p.write_text(s)
