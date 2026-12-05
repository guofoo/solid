use super::*;

pub(in crate::object_list) fn row_template(row: &ObjectRow, removing: &[u64]) -> LiveId {
    if row.selected { id!(ItemSelected) } else if row.picked { id!(ItemPicked) } else if !row.heading && removing.contains(&row.id) { id!(ItemRemoving) } else { id!(Item) }
}

impl ObjectListRef {
    #[cfg(test)]
    pub fn removal_rows(&self) -> Vec<u64> {
        self.borrow().map(|list| list.rows.iter().filter(|r| row_template(r, &list.removing) == id!(ItemRemoving))
            .map(|r| r.id).collect()).unwrap_or_default()
    }

    /// The rows the tree draws lit, as it draws them.
    #[cfg(test)]
    pub fn lit_rows(&self) -> Vec<ObjectRow> {
        self.borrow().map(|inner| inner.rows.iter().filter(|row| row.selected).cloned().collect()).unwrap_or_default()
    }

    #[cfg(test)]
    pub fn picked_rows(&self) -> Vec<(u64, bool)> {
        self.borrow().map(|inner| inner.rows.iter().filter(|r| r.picked).map(|r| (r.id,r.heading)).collect()).unwrap_or_default()
    }
}
