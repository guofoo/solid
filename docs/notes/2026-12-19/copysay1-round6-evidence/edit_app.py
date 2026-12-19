from pathlib import Path
p=Path('app/src/patterns/tests/copy_sequences.rs')
s=p.read_text()
def sub(a,b,c):
 global s
 i=s.index(a);s=s[:i]+c+s[s.index(b,i):]
s=s.replace('    left: bool,','    left: bool,\n    forgotten: bool,').replace('        left: false,','        left: false,\n        forgotten: false,')
s=s.replace('        let mut hole = format!("{} at Point 4", self.rows[1].label());','''        let mut hole = self.rows[1].label();
        if !self.rows[1].forgotten {
            hole.push_str(" at Point 4");
        }''').replace('        for row in &self.rows[2..] {','        for row in self.rows[2..].iter().filter(|row| !row.forgotten) {').replace('        if self.whole {','        if self.whole && !self.rows[2].forgotten {')
sub('    // Save hands','    fn support(','''    // An older writer keeps the owners but loses every departed kind.
    // A subsequent removal here can supply a new record of its own.
    fn after_older_save(&self) -> Self {
        let mut book = self.clone();
        for row in &mut book.rows[1..] {
            row.forgotten = row.left;
        }
        book
    }

    fn rim(&self) -> String {
        if self.rows[1..].iter().any(|r| r.left && !r.forgotten) {
            self.edge()
        } else if self.rows[1].left {
            format!("the round rim at {}", self.edge())
        } else {
            format!("the rim of {}", self.hole())
        }
    }

''')
s=s.replace('        assert!(self.whole && self.rows[2].left);','''        assert!(self.whole && self.rows[2].left);
        if self.rows[2].forgotten {
            return format!("the top of {}", self.rows[0].label());
        }''')
sub('                let rim = if book.failed()', '                self.compare(', '                let rim = book.rim();\n')
sub('        // A snapshot need not','        self.compare(at, "pick"', '        self.compare(at, "stored", &pick.description, &book.at_loss);\n')
sub('                let (id, slot) = match holder {','                self.read(&back','')
s=s.replace('            let mut expected = item.pick_names.clone();\n            for (slot, name) in expected.iter_mut().enumerate() {','            for (slot, name) in item.pick_names.iter().enumerate() {')
s=s.replace('_ => book.saved(),','_ => book.edge(),').replace('&saved.description, &shown);','&saved.description, &pick.description);').replace('                pick.description = words;\n','').replace('expected == other.pick_names','item.pick_names == other.pick_names')
s=s.replace('        self.returned.compare(at, "older Save", &returned.to_json(), &old);','''        self.returned.compare(at, "older Save", &returned.to_json(), &old);
        let older = book.after_older_save();''')
sub('                self.returned.compare(\n                    at,\n                    "returned description",','    fn finish(&self)', '''                self.returned.compare(at, "returned description", &after.description, &pick.description);
                let expected = match (holder, slot) {
                    (Holder::Dimension(_, _), 0) => older.support(),
                    _ => older.edge(),
                };
                self.returned.compare(at, "shown on return", &returned.pick_description(after), &expected);
            }
        }
        read_return(&mut self.returned, &returned, holder, &older, at, engine);
    }

''')
s=s.replace('holder: Holder, saved: &str, at:', 'holder: Holder, book: &Ledger, at:').replace('expected_edge(saved, true)','expected_edge(&book.edge(), true)').replace('the centre of {saved} = 9 mm"','the centre of {} = 9 mm", book.rim()').replace('&pick.description, saved);','&pick.description, &book.at_loss);').replace('&d.pick_description(pick), saved);','&d.pick_description(pick), &book.edge());')
s=s.replace('an_older_save_freezes_the_sentence_through_a_rename_and_another_loss','an_older_save_drops_only_the_departed_kinds_through_a_rename_and_another_loss').replace('let (start, holder, mut book) = drawing','let (start, holder, initial) = drawing').replace('                let mut d = start.build_snapshot();','                let mut book = initial.clone();\n                let mut d = start.build_snapshot();').replace('                let saved = book.edge();','                book.at_loss = book.edge();')
s=s.replace('                let id = book.rows[2].id;', '                let mut older = book.after_older_save();\n                let id = book.rows[2].id;').replace('                back.rename_row(id, "New row name").unwrap();','                back.rename_row(id, "New row name").unwrap();\n                older.rows[2].name = "New row name".into();').replace('                assert!(back.release(id));','                assert!(back.release(id));\n                older.rows[2].left = true;\n                older.at_loss = older.edge();').replace('holder, &saved,','holder, &older,')
p.write_text(s)
