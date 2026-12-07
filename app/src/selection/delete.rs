use super::*;

impl State {
    pub(crate) fn delete_selection(&mut self) -> String {
        self.delete_selected(false)
    }

    pub(crate) fn delete_whole_parts(&mut self) -> String {
        self.delete_selected(true)
    }

    fn delete_selected(&mut self, whole: bool) -> String {
        let plan = match self.delete_targets(whole) { Ok(plan) => plan, Err(reason) => return reason };
        if plan.asks() {
            let answer = format!("Nothing is deleted yet: answer {} or Cancel above", plan.confirm_label());
            self.delete_question = Some(plan);
            return answer;
        }
        let headings = &self.chosen.headings;
        if whole || plan.selected.iter().all(|id| headings.contains(id)) {
            return self.delete_planned(&plan);
        }
        match self.doc.delete_unasked(&plan.selected, headings) {
            Err(reason) => reason,
            Ok((_, message, feature)) => {
                self.select_result(Vec::new());
                if feature && !self.delete_hint_shown {
                    // Counted as shown when the bar shows it (`App::show_edit_status`). A value beside the receipt, said while nothing follows it (status1, N-137
                    // point 5: nothing cuts a sentence after it is made).
                    let mut holds = self.receipt_holds.get();
                    holds.hint = true;
                    self.receipt_holds.set(holds);
                }
                message
            }
        }
    }

    /// Yes to Delete's question: every row it named goes, in one step; nothing else does.
    pub(crate) fn delete_planned(&mut self, plan: &solid_model::DeletePlan) -> String {
        match self.doc.delete_planned(plan) {
            Err(reason) => reason,
            Ok((_, message)) => {
                self.select_result(Vec::new());
                if self.rollback.is_some_and(|id| self.doc.item(id).is_none()) { self.rollback = None; }
                message
            }
        }
    }

    /// "Delete Cut 1 only": the selected rows as before v0.34, when the plan is still current;
    /// what was built on them stays and shows as failed with its reason.
    pub(crate) fn delete_alone(&mut self, plan: &solid_model::DeletePlan) -> String {
        if plan.alone_label().is_none() || plan.revision() != self.doc.revision() {
            return "The document changed while Delete asked. Nothing was deleted; press Delete again".into();
        }
        let Ok(current) = self.delete_targets(false) else { return "The selection changed. Press Delete again".into() };
        if current != *plan { return "The selection changed. Press Delete again".into(); }
        match self.doc.delete_rows(&plan.selected, &self.chosen.headings) {
            Err(reason) => reason,
            Ok((_, message, _)) => {
                self.select_result(Vec::new());
                message
            }
        }
    }
}

#[cfg(test)]
impl State {
    pub(crate) fn confirm_whole_part_deletion(&mut self) -> String {
        assert!(self.delete_whole_parts().starts_with("Nothing is deleted yet"));
        let plan = self.delete_question.take().unwrap();
        self.delete_planned(&plan)
    }
}
