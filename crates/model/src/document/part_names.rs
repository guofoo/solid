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
        let mut parts: Vec<_> = self
            .roots()
            .into_iter()
            .filter(|r| r.is_body())
            .filter_map(|root| {
                let mut stock = root;
                // Save still has to serialize a broken edit so the reader can reject
                // its bytes. A cyclic stock chain cannot supply a part heading.
                for _ in 0..self.items.len() {
                    let Some(input) = stock.input_ids().next()
                        .and_then(|id| self.item(*id)).filter(|i| i.is_body())
                    else { return Some((root.id, stock)); };
                    stock = input;
                }
                None
            })
            .collect();
        parts.sort_by_key(|(_, stock)| self.index.locations[&stock.id]);
        parts
    }

    /// Each part's root and its stock, the item whose row is the part's heading.
    pub(crate) fn part_stock_ids(&self) -> Vec<(ItemId, ItemId)> {
        self.part_stocks().into_iter().map(|(root, stock)| (root, stock.id)).collect()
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
                        // A default heading never takes a name a row already has: a feature's,
                        // or a heading a person gave (review I3, finding 12).
                        let taken = |n: u64| {
                            let name = format!("Part {n}");
                            self.items.iter().any(|i| i.name.trim() == name || i.part_name.as_deref().map(str::trim) == Some(name.as_str()))
                        };
                        while reserved.contains(&n) || taken(n) || !used.insert(n) {
                            n += 1;
                        }
                        n
                    });
                (root, stock, number)
            })
            .collect()
    }

    pub(crate) fn remember_part_numbers(&mut self) {
        self.part_labels.take();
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

    pub fn part_headings(&self) -> &[(ItemId, String)] {
        self.part_labels.get_or_init(|| self.numbered_stocks()
            .into_iter()
            .map(|(root, s, n)| (root, s.part_name.clone().unwrap_or_else(|| stock_name(s, n))))
            .collect())
    }

    pub fn part_names(&self) -> HashMap<ItemId, String> {
        self.part_headings().iter().cloned().collect()
    }

    pub fn part_name(&self, root: ItemId) -> Option<String> {
        self.part_headings()
            .into_iter()
            .find(|(id, _)| *id == root)
            .map(|(_, s)| s.clone())
    }

    /// The name a person gave this part, or an imported part's own name; `None` for a
    /// part still called by its default heading ("Part 2").
    pub fn part_own_name(&self, root: ItemId) -> Option<String> {
        let (_, stock, _) = self.numbered_stocks().into_iter().find(|(id, _, _)| *id == root)?;
        match &stock.part_name {
            Some(name) => Some(name.clone()),
            None if matches!(stock.kind, Kind::Imported(_)) => Some(stock.name.clone()),
            None => None,
        }
    }

    /// A person's rename of a part's heading, through the one check every row's name goes
    /// through (`name_in_use`). One undo step.
    pub fn rename_part_row(&mut self, root: ItemId, text: &str) -> Result<(), String> {
        let text = text.trim();
        let kept = self.part_name(root).unwrap_or_default();
        if text.is_empty() { return Err(format!("Name cannot be empty. Kept {kept}")); }
        if text == kept { return Ok(()); }
        // An imported part's heading is its stock's own name: that row may keep it.
        let stock = self.part_stock_ids().into_iter().find(|(r, _)| *r == root).map(|(_, s)| s);
        let imported = stock.and_then(|s| self.item(s)).is_some_and(|i| matches!(i.kind, Kind::Imported(_)));
        let taken = self.row_names().into_iter().any(|(row, other)| other.trim() == text
            && Some(row) != stock.map(RowName::Heading) && !(imported && Some(row) == stock.map(RowName::Item)));
        if taken {
            return Err(format!("Another row is named {text}. Each row needs a name of its own. Kept {kept}"));
        }
        if self.rename_part(root, text) { Ok(()) } else { Err(format!("Kept {kept}")) }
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
