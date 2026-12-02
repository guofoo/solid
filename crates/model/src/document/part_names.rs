//! The first body in a history is its part's identity. Item IDs are never reused,
//! including across Undo. A new feature therefore needs no name transfer.
use super::*;

fn stock_name(stock: &Item, number: u64) -> String {
    if matches!(stock.kind, Kind::Imported(_)) {
        stock.name.clone()
    } else {
        format!("Part {number}")
    }
}

impl Document {
    fn part_stocks(&self) -> Vec<(ItemId, &Item)> {
        let by_id: HashMap<_, _> = self.items.iter().enumerate().map(|(index, i)| (i.id, (index, i))).collect();
        let mut parts: Vec<_> = self
            .roots()
            .into_iter()
            .filter(|r| r.is_body())
            .map(|root| {
                let mut stock = root;
                while let Some(input) = stock
                    .input_ids()
                    .next()
                    .and_then(|id| by_id.get(id).map(|(_, item)| *item))
                    .filter(|i| i.is_body())
                {
                    stock = input;
                }
                (root.id, stock)
            })
            .collect();
        parts.sort_by_key(|(_, stock)| by_id[&stock.id].0);
        parts
    }

    fn numbered_stocks(&self) -> Vec<(ItemId, &Item, u64)> {
        let parts = self.part_stocks();
        let reserved: HashSet<_> = parts
            .iter()
            .filter_map(|(_, s)| self.part_numbers.get(&s.id).copied())
            .collect();
        let mut used = HashSet::new();
        parts
            .into_iter()
            .enumerate()
            .map(|(index, (root, stock))| {
                let number = self
                    .part_numbers
                    .get(&stock.id)
                    .copied()
                    .filter(|n| used.insert(*n))
                    .unwrap_or_else(|| {
                        let mut n = index as u64 + 1;
                        while reserved.contains(&n) || !used.insert(n) {
                            n += 1;
                        }
                        n
                    });
                (root, stock, number)
            })
            .collect()
    }

    pub(crate) fn remember_part_numbers(&mut self) {
        let visible: Vec<_> = self.numbered_stocks().into_iter().map(|(_, s, n)| (s.id, n)).collect();
        for (stock, number) in visible {
            self.part_numbers.entry(stock).or_insert(number);
        }
    }

    /// Names and exceptional numbers needed to reproduce these headings on open.
    pub(crate) fn stored_headings(&self) -> (HashMap<ItemId, &str>, HashMap<ItemId, u64>) {
        let mut names: HashMap<_, _> = self
            .items
            .iter()
            .filter_map(|s| Some((s.id, s.part_name.as_deref()?)))
            .collect();
        let mut numbers = HashMap::new();
        for (index, (_, stock, number)) in self.numbered_stocks().into_iter().enumerate() {
            let ordinal = index as u64 + 1;
            if stock.part_name.as_deref() == Some(stock_name(stock, ordinal).as_str()) {
                names.remove(&stock.id);
            } else if stock.part_name.is_none() && ordinal != number && !matches!(stock.kind, Kind::Imported(_)) {
                numbers.insert(stock.id, number);
            }
        }
        (names, numbers)
    }

    pub fn part_headings(&self) -> Vec<(ItemId, String)> {
        self.numbered_stocks()
            .into_iter()
            .map(|(root, s, n)| (root, s.part_name.clone().unwrap_or_else(|| stock_name(s, n))))
            .collect()
    }

    pub fn part_names(&self) -> HashMap<ItemId, String> {
        self.part_headings().into_iter().collect()
    }

    pub fn part_name(&self, root: ItemId) -> Option<String> {
        self.part_headings()
            .into_iter()
            .find(|(id, _)| *id == root)
            .map(|(_, s)| s)
    }

    pub fn rename_part(&mut self, root: ItemId, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        let Some((_, stock, n)) = self.numbered_stocks().into_iter().find(|(id, _, _)| *id == root) else {
            return false;
        };
        let name = (text != stock_name(stock, n)).then(|| text.to_owned());
        self.change(stock.id, |s| s.part_name = name)
    }
}
