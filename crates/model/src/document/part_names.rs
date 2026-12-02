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
        self.part_stocks().into_iter().enumerate().map(|(n, (root, stock))|
            (root, stock.part_name.clone().unwrap_or_else(|| format!("Part {}", n + 1)))).collect()
    }

    pub fn part_name(&self, root: ItemId) -> Option<String> {
        self.part_names().remove(&root)
    }

    pub fn rename_part(&mut self, root: ItemId, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() { return false; }
        let Some((n, (_, stock))) = self.part_stocks().into_iter().enumerate().find(|(_, (id, _))| *id == root) else { return false };
        let name = (text != format!("Part {}", n + 1)).then(|| text.to_owned());
        self.change(stock.id, |i| i.part_name = name)
    }
}
