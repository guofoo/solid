from pathlib import Path
d=Path('crates/engine/src')
def edit(f,*pairs):
 p=d/f
 s=p.read_text()
 for a,b in pairs:
  assert a in s,a
  s=s.replace(a,b,1)
 p.write_text(s)
edit('shell.rs',('mod direct;', 'mod direct;\npub(crate) use direct::bevel_tool;'))
edit('shell/direct/mod.rs',('mod convex;', 'mod convex;\npub(crate) use convex::bevel_tool;'))
edit('mesh_engine.rs',('struct BuildPicks {','''struct BuildPicks {
    /// Triangle Fillet whose new rails went past an end of the old edge.
    extended_round: Option<csg::NodeId>,'''),
('let cut = blend_checked(graph, engine, stop, source, edges, *size, round)?;', '''let cut = blend_checked(graph, engine, stop, source, edges, *size, round, !round && picks.extended_round == Some(source))?;
            if round && cut.extended { picks.extended_round = Some(cut.node); }'''),
('struct CheckedBlend {','struct CheckedBlend {\n    extended: bool,'),
('size: f64, round: bool,\n) -> Result<CheckedBlend','size: f64, round: bool, joined_round: bool,\n) -> Result<CheckedBlend'),
('''    let blend = crate::finish::blend(graph, source, &mesh, edges, size, round, stop)?;
    let result = engine.evaluator.mesh(graph, blend.node, Some(stop)).map_err(|e| build_error(graph, e))?;''','''    let mut blend = crate::finish::blend(graph, source, &mesh, edges, size, round, stop, false)?;
    let mut result = engine.evaluator.mesh(graph, blend.node, Some(stop)).map_err(|e| build_error(graph, e))?;
    if joined_round && !crate::shell::closed(&result) {
        blend = crate::finish::blend(graph, source, &mesh, edges, size, round, stop, true)?;
        result = engine.evaluator.mesh(graph, blend.node, Some(stop)).map_err(|e| build_error(graph, e))?;
    }'''),
('Ok(CheckedBlend { node: blend.node','Ok(CheckedBlend { extended: blend.extended(), node: blend.node'),
('blend_checked(graph, engine, stop, source, edges, size, false)', 'blend_checked(graph, engine, stop, source, edges, size, false, false)'))
edit('finish.rs',('pub(super) fn mesh_finish_error', '''impl Blend {
    pub(super) fn extended(&self) -> bool { self.rails.iter().any(|end| end.advance > 1e-7) }
}

pub(super) fn mesh_finish_error'''),
('    stop: &dyn Fn() -> bool,\n) -> Result<Blend','    stop: &dyn Fn() -> bool,\n    mitre: bool,\n) -> Result<Blend'),
('let mut tool = if matches!(c.shape, cad::EdgeShape::Line { .. }) {','''let mut tool = if mitre {
            if count != 1 || c.closed || c.concave || !matches!(c.shape, cad::EdgeShape::Curve) {
                return Err(crate::finish_refusal::refusal(round, size, None, None));
            }
            crate::shell::bevel_tool(mesh, c, size, stop).ok_or("unsupported mitre".to_string())
        } else if matches!(c.shape, cad::EdgeShape::Line { .. }) {'''),
('for (mode, tools) in [(BoolMode::Difference, cuts), (BoolMode::Union, fills)] {','''let cut = if mitre { BoolMode::Intersection } else { BoolMode::Difference };
    for (mode, tools) in [(cut, cuts), (BoolMode::Union, fills)] {'''))
edit('finish/rails.rs',('    advance: f64,','    pub(super) advance: f64,'),('            &|| false,\n','            &|| false, false,\n'))
