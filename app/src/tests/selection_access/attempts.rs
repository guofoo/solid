use super::*;

#[test]
#[should_panic(expected = "exposes sneak")]
fn a_new_public_mutable_accessor_in_the_module_is_refused() {
    check("impl Selection { pub(crate) fn sneak(&mut self) -> &mut Vec<ItemId> { &mut self.selection } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes copy")]
fn copying_the_persons_rows_past_inputs_is_refused() {
    check("impl State { pub(crate) fn copy(&mut self) -> Vec<ItemId> { self.chosen.rows().to_vec() } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes copy")]
fn copying_a_visits_operands_past_inputs_is_refused() {
    check("impl Visit { pub(crate) fn copy(&self) -> Vec<ItemId> { self.operands.rows().to_vec() } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes overwrite")]
fn a_unit_result_cannot_write_the_tools_picks_into_the_selection() {
    check("impl State { fn overwrite(&mut self) { self.chosen = self.inputs().clone(); } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "Visit members must be private")]
fn a_visit_cannot_expose_operands_to_destructuring() {
    check("pub(crate) struct Visit { pub(crate) operands: Selection }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes overwrite")]
fn a_unit_result_cannot_copy_the_tools_rows_via_the_selection_writer() {
    check("impl State { fn overwrite(&mut self) { self.select_result(self.inputs().rows().to_vec()); } }", Path::new("selection.rs"));
}
