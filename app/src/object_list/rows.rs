use super::*;
#[path = "marking.rs"] mod marking;
pub(super) use marking::row_template;

impl ObjectListRef {
    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<ObjectRow>) {
        if let Some(mut inner) = self.borrow_mut() {
            if inner.rows != rows {
                inner.deepest = rows.iter().map(|r| r.depth).max().unwrap_or(0);
                inner.row_indices = rows.iter().enumerate().map(|(i, row)| ((row.id, row.heading), i)).collect();
                inner.selected = rows.iter().filter(|row| row.selected).map(|row| (row.id, row.heading)).collect();
                inner.picked = rows.iter().filter(|row| row.picked).map(|row| (row.id, row.heading)).collect();
                inner.rows = rows;
                inner.view.redraw(cx);
            }
        }
    }

    pub fn set_selection(&self, cx: &mut Cx, ids: &[(u64, bool)], picked: &[(u64, bool)], removing: &[u64]) {
        let Some(mut inner) = self.borrow_mut() else { return };
        if inner.selected == ids && inner.picked == picked && inner.removing == removing { return; }
        inner.removing.clear();
        inner.removing.extend_from_slice(removing);
        for id in std::mem::take(&mut inner.picked) {
            if let Some(&i) = inner.row_indices.get(&id) { inner.rows[i].picked = false; }
        }
        for id in picked {
            if let Some(&i) = inner.row_indices.get(id) { inner.rows[i].picked = true; }
        }
        inner.picked.extend_from_slice(picked);
        for id in std::mem::take(&mut inner.selected) {
            if let Some(&i) = inner.row_indices.get(&id) { inner.rows[i].selected = false; }
        }
        for id in ids {
            if let Some(&i) = inner.row_indices.get(id) { inner.rows[i].selected = true; }
        }
        inner.selected.extend_from_slice(ids);
        inner.view.redraw(cx);
    }

    pub fn name_press_count(&self, id: u64) -> u32 {
        self.borrow_mut().and_then(|mut list| list.name_press.take())
            .filter(|&(row, _)| row == id).map_or(1, |(_, count)| count)
    }

    /// The item shown in row `index`.
    pub fn target(&self, index: usize) -> Option<(u64, bool)> {
        self.borrow().and_then(|inner| inner.rows.get(index).map(|row| (row.id, row.heading)))
    }
}
