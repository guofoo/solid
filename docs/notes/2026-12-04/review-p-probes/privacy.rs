// Review P: does the compiler refuse, outside the module, the spellings that pass the text guard?
mod selection {
    #[derive(Default)]
    pub(crate) struct Selection { selection: Vec<u64> }
    impl Selection {
        pub(crate) fn rows_mut(&mut self) -> &mut Vec<u64> { &mut self.selection }
    }
}
use selection::Selection;
struct State { chosen: Selection }
#[cfg(s1)] fn s1(s: &State) -> usize { let Selection { selection, .. } = &s.chosen; selection.len() }
#[cfg(s5)] fn s5() -> Selection { Selection { selection: Vec::new() } }
#[cfg(s6)] fn s6(s: &State) -> usize { s.chosen.r#selection.len() }
#[cfg(s2)] fn s2(s: &mut State) -> &mut Vec<u64> { s.chosen.rows_mut() }
fn main() { let _ = State { chosen: Selection::default() }; }
