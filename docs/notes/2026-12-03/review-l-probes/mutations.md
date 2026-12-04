Mutations put back one at a time (reverted after each), then `cargo test -p solid-model --lib delete_table`:
F4 delete_plan.rs radial end: stock chain only (pre-637996ac)        -> table FAILS (2 cells: CylinderEnd by ToolBranch, ToolBranchTwoDeep)
F3 deletion.rs receipt without the row's own sketches (pre-637996ac)  -> table PASSES; control delete_references fails
F9 finish.rs projection re-pointed to the stock, not the survivor     -> table PASSES; control an_inner_operands_projected... fails
NB delete_plan.rs needs_body without Tool (the branch's repair undone) -> table FAILS, 11 cells (as the author says)
M4 finish.rs splice_source keeps the child's own placement (a moved part jumps) -> table PASSES; all 110 model lib tests and delete_only_states, delete_references, delete_with_dependents pass; probe L4 shows the base going from x=30, 30 deg to the origin
