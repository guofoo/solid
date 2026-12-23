from pathlib import Path
src=Path("crates/engine/src")
p=src/'mesh_engine.rs'
s=p.read_text()
i=s.index('    pub fn build_within(')
j=s.index('\n',i)
s=s[:j]+r'''
        crate::shell::WHY.set("other");
        let entry = if self.exact.is_none() {"mesh"} else if self.preview_first {"cmd"} else {"new"};
        let r=self.measured(solid,allowance);
        let name=std::thread::current();
        let info=match &r {
            Ok(m)=>{
                let (v,a)=(m.shown_volume(0.),m.shown_area(0.));
                let show=|x:Option<f64>|x.map(|y|format!("{y:.3}")).unwrap_or_else(||"na".into());
                format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t-",if m.exact{"exact"}else{"tri"},v.value,a.value,show(v.readable(None)),show(a.readable(None)),crate::shown_step(v.error),crate::shown_step(a.error),v.error,a.error)
            }
            Err(e)=>format!("refused\t-\t-\t-\t-\t-\t-\t-\t-\t{}",e.message.replace(['\n','\t']," "))
        };
        eprintln!("MEAS\t{}\t{entry}\t{}\t{info}",name.name().unwrap_or("-"),crate::shell::WHY.get());
        r
    }
    fn measured(&mut self, solid:&Solid, allowance:Duration)->Result<Arc<Mesh>,BuildError>{
'''+s[j:]
i=s.index('impl Engine for MeshEngine {')
s=s[:i]+s[i:].replace('self.build_cancellable(solid, &|| false)','self.build_within(solid, Duration::from_secs(120))',1)
p.write_text(s)
p=src/'shell.rs'
s=p.read_text().replace('mod mitres;',"""mod mitres;
thread_local! { pub(crate) static WHY:std::cell::Cell<&'static str>=const {std::cell::Cell::new("other")}; }""").replace('return push(graph, Op::Mesh { mesh: Arc::new(body)', 'WHY.set("direct"); return push(graph, Op::Mesh { mesh: Arc::new(body)').replace('if let Some(tool) = prism_tool {','if let Some(tool) = prism_tool { WHY.set("prism");').replace('if let Some(cavity) = mitres::cutter(mesh, t, opened, stop) {','WHY.set("planes");\n    if let Some(cavity) = mitres::cutter(mesh, t, opened, stop) {\n        WHY.set("cutter");')
p.write_text(s)
p=src/'shell/mitres.rs'
s=p.read_text().splitlines(True)
for i,l in enumerate(s):
    if 106<i+1<=245 and 'return None;' in l:
        s[i]=l.replace('return None;',f'super::WHY.set("L{i+1}"); return None;')
    if 160<i+1<=246 and i+1!=171 and '?;' in l:
        s[i]=l.replace('?;',f'.or_else(||{{super::WHY.set("L{i+1}");None}})?;')
p.write_text(''.join(s))
