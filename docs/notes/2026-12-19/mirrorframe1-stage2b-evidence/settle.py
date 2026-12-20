from pathlib import Path
D=Path(__file__).parent
s=(D.parent/'main/crates/model/examples/law_corpus.rs').read_text()
s=s.replace('fn main(){','''struct Final(MeshEngine);
impl Engine for Final {
 fn build(&mut self, solid: &solid_engine::Solid) -> Result<std::sync::Arc<solid_engine::Mesh>,solid_engine::BuildError> {
  self.0.build_within(solid, std::time::Duration::from_secs(120))
 }
 fn begin_batch(&mut self){self.0.begin_batch()}
}
fn main(){''').replace('let mut engine=MeshEngine::new();','let mut engine=Final(MeshEngine::new());').replace(' let path=l.split', ''' if !["baseline_corpus","law_corpus"].into_iter().any(|c|fs::read_to_string(d.join(c).join(format!("{idx}.tsv"))).unwrap().contains("\\tfalse\\t")) {continue}
 let path=l.split''')
for sub in ['main','law']:(D.parent/sub/'crates/model/examples/settle.rs').write_text(s)
