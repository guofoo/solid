//! A heading belongs to the stock at the beginning of the part's history.
//! Wrapping or removing features leaves this identity in place.
use super::*;

impl Document {
    fn part_stocks(&self) -> Vec<(ItemId, &Item)> {
        let by_id: HashMap<_, _> = self.items.iter().map(|i| (i.id, i)).collect();
        let mut parts: Vec<_> = self.roots().into_iter().filter(|r| r.is_body()).map(|root| {
            let mut stock = root;
            while let Some(input) = stock.input_ids().next().and_then(|id| by_id.get(id)).filter(|i| i.is_body()) {
                stock = input;
            }
            (root.id, stock)
        }).collect();
        parts.sort_by_key(|(_, stock)| stock.id);
        parts
    }

    pub fn part_names(&self) -> HashMap<ItemId, String> {
        self.part_headings().into_iter().collect()
    }

    /// Whole-part rows in the order their stocks were made.
    pub fn part_headings(&self) -> Vec<(ItemId,String)> {
        self.headings_without(None)
    }

    fn headings_without(&self, ignore: Option<ItemId>) -> Vec<(ItemId, String)> {
        let parts = self.part_stocks();
        let mut taken: HashSet<String> = parts.iter().filter(|(id, _)| Some(*id) != ignore)
            .filter_map(|(_, stock)| stock.part_name.clone()).collect();
        parts.into_iter().enumerate().map(|(index, (root, stock))| {
            let name = stock.part_name.as_ref().filter(|_| Some(root) != ignore).cloned().unwrap_or_else(|| {
                let mut n = index + 1;
                while !taken.insert(format!("Part {n}")) { n += 1; }
                format!("Part {n}")
            });
            (root, name)
        }).collect()
    }

    // Absorbing another part can change the ordinal of several surviving stocks. Keep
    // their existing headings in this same combination edit, including across reopen.
    pub(super) fn keep_part_names(&mut self, previous: HashMap<ItemId, String>) {
        let headings = self.part_names();
        let changes: HashMap<_, _> = self.part_stocks().into_iter().filter_map(|(root, stock)| {
            let name = previous.get(&stock.id)?;
            (headings.get(&root) != Some(name)).then(|| (stock.id, name.clone()))
        }).collect();
        for stock in &mut self.items {
            if let Some(name) = changes.get(&stock.id) { stock.part_name = Some(name.clone()); }
        }
    }

    pub(super) fn names_by_stock(&self) -> HashMap<ItemId, String> {
        let mut names = self.part_names();
        self.part_stocks().into_iter().filter_map(|(root, stock)| Some((stock.id, names.remove(&root)?))).collect()
    }

    pub fn part_name(&self, root: ItemId) -> Option<String> {
        self.part_names().remove(&root)
    }

    pub fn rename_part(&mut self, root: ItemId, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() { return false; }
        let Some((_, stock)) = self.part_stocks().into_iter().find(|(id, _)| *id == root) else { return false };
        let name = (Some(text) != self.headings_without(Some(root)).iter().find(|(id,_)| *id==root).map(|(_,name)|name.as_str())).then(|| text.to_owned());
        self.change(stock.id, |i| i.part_name = name)
    }
}
