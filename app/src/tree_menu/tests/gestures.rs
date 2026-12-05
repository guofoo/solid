use super::*;

impl App {
    pub(crate) fn menu_labels(&self, target: Target) -> Vec<&'static str> {
        self.s.context_entries(target).into_iter().map(|e| e.0).collect()
    }

    pub(crate) fn view_menu_command(&self, target: Target, label: &str) -> Option<Command> {
        let entry = self.s.context_entries(target).into_iter().find(|entry| entry.0 == label)?;
        match entry.1 { Operation::Run(command) if !entry.1.leaves_visit() => Some(command), _ => None }
    }

    pub(crate) fn choose_menu_entry(&mut self, cx: &mut Cx, target: Target, label: &str) {
        self.open_tree_menu(cx, dvec2(12., 12.), target);
        let menu = self.ui.widget(cx, ids!(tree_menu));
        let index = menu.borrow::<TreeMenu>().unwrap().entries.iter().position(|entry| entry.0 == label).unwrap();
        self.choose_popup_index(cx, index);
    }

    pub(crate) fn select_other_hits(&mut self, cx: &mut Cx, target: Target, hits: &[PickedPart]) {
        self.open_tree_menu(cx, dvec2(12., 12.), target);
        let menu = self.ui.widget(cx, ids!(tree_menu));
        let index = menu.borrow::<TreeMenu>().unwrap().entries.iter().position(|e| e.0 == "Select Other").unwrap();
        let actions = cx.capture_actions(|cx| cx.widget_action(menu.widget_uid(), MenuAction::Chosen(index)));
        assert!(self.input_scope(cx, |app, cx| app.take_menu_choice(cx, &actions, |_, _, _| hits.to_vec())));
    }

    pub(crate) fn other_list(&mut self, cx: &mut Cx, hits: &[PickedPart]) -> Vec<String> {
        self.show_other(cx, dvec2(12., 12.), hits.iter().copied());
        self.ui.widget(cx, ids!(tree_menu)).borrow::<TreeMenu>().unwrap().entries.iter().map(|entry| entry.0.clone()).collect()
    }

    pub(crate) fn choose_popup_index(&mut self, cx: &mut Cx, index: usize) {
        let menu = self.ui.widget(cx, ids!(tree_menu));
        let actions = cx.capture_actions(|cx| cx.widget_action(menu.widget_uid(), MenuAction::Chosen(index)));
        self.handle_actions(cx, &actions);
    }
}
