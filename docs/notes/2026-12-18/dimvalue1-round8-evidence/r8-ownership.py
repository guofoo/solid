from pathlib import Path
root=Path("app/src")
def change(file,before,after,n=1):
 p=root/file
 s=p.read_text()
 assert s.count(before)==n,(file,before,s.count(before))
 p.write_text(s.replace(before,after))
file="dimensions/ask.rs"
change(file,'Law S (N-422, N-423, N-434).','Law S (N-422, N-423, N-434, N-450).')
p=root/file
s=p.read_text()
i=s.index("/// An ask waiting for the sketch")
j=s.index("/// What a click elsewhere",i)
s=s[:i]+'''/// What a field exit needs from its worker answer. This controls the
/// receipt and focus only. Ownership is determined from the submitted field.
#[derive(Clone, Copy)]
pub(crate) enum WorkerExit {
    Return(Source),
    Blur(AskEnd),
    // Save, replay and reply have their own completion paths.
    Independent,
}

#[derive(Clone, Copy)]
pub(crate) struct Waiting {
    pub ask: Ask,
    pub exit: WorkerExit,
}

'''+s[j:]
i=s.index("    /// The ask's text taken by an exit")
j=s.index("                // If Return interrupts",i)
s=s[:i]+'''    /// The pending edit already owns this ask. A blur ends it now,
    /// while Return keeps it open for the worker's answer.
    pub(crate) fn ask_on_worker(&mut self, cx: &mut Cx, exit: WorkerExit) {
        match exit {
            WorkerExit::Return(source) => {
'''+s[j:]
i=s.index('                Some(Waiting::Answer')
j=s.index('    /// The sketch worker',i)
s=s[:i]+'''            }
            WorkerExit::Blur(reason) => { self.end_ask(cx, reason); }
            WorkerExit::Independent => {}
        }
    }

'''+s[j:]
s=s.replace('match waiting {\n            Waiting::Answer(ask, source) => {','match waiting.exit {\n            WorkerExit::Return(source) => {\n                let ask = waiting.ask;').replace('Waiting::Said => self.ask_said = Some(Said::new(message)),','WorkerExit::Blur(_) => self.ask_said = Some(Said::new(message)),\n            WorkerExit::Independent => {}')
p.write_text(s)
file="commands.rs"
p=root/file
s=p.read_text()
i=s.index('            if self.start_field_edit(')
j=s.index('                return FieldCommit::Taken;',i)
s=s[:i]+'''            use dimensions::ask::{AskEnd, WorkerExit};
            let response = match (&exit, source) {
                (FieldExit::Return(_), Some(source)) => WorkerExit::Return(source),
                (FieldExit::Blur(_), _) => WorkerExit::Blur(if actions.is_some() {
                    AskEnd::TakenByClick
                } else { AskEnd::TakenByCommand }),
                _ => WorkerExit::Independent,
            };
            if self.start_field_edit(cx, key, id, field, shown, &exit, response) {
'''+s[j:]
p.write_text(s)
for file in ['save_hand.rs','replies.rs','field_choices.rs','deferred_input.rs']:
 p=root/file
 lines=p.read_text().splitlines(keepends=True)
 for i,l in enumerate(lines):
  if 'self.start_field_edit(' in l or 'self.enter_field(' in l:
   lines[i]=l.replace('&exit)', '&exit, dimensions::ask::WorkerExit::Independent)')
 p.write_text(''.join(lines))
file='panel_text.rs'
change(file,'shown: &str, exit: &FieldExit,\n    ) -> bool {','shown: &str, exit: &FieldExit, response: dimensions::ask::WorkerExit,\n    ) -> bool {',2)
change(file,'self.enter_field(cx, key, owner, field, shown, exit)','self.enter_field(cx, key, owner, field, shown, exit, response)')
change(file,'self.start_dimension_edit(cx, owner, field, shown, exit)','self.start_dimension_edit(cx, owner, field, shown, exit, response)')
file='dimension_edit.rs'
change(file,'    pub(super) ask: Option<dimensions::ask::Waiting>,\n}', '''    ask: Option<dimensions::ask::Waiting>,
}

impl Pending {
    pub(super) fn ask(&self) -> Option<dimensions::ask::Waiting> {
        self.ask
    }
}''')
change(file,'        exit: &FieldExit,\n    ) -> bool {','        exit: &FieldExit,\n        response: dimensions::ask::WorkerExit,\n    ) -> bool {')
change(file,'let submitted = (owner, visible_field, text.clone());','let submitted = (owner, visible_field, text.clone(), response);')
change(file,'        submitted: Option<(ItemId, Field, String)>,','        submitted: Option<(ItemId, Field, String, dimensions::ask::WorkerExit)>,')
change(file,'''                self.dimension_edit = Some(Pending {
                    revision,
                    ready,
                    submitted,
                    ask: None,
                });
                self.status(cx, "Solving sketch");''','''                // N-450. Capture ownership before Save or a blur ends the
                // ask. A drawing submits no field and keeps its ordinary wait.
                let (submitted, ask) = match submitted {
                    Some((owner, field, text, exit)) => {
                        let ask = self.ask().filter(|a| a.sketch == owner && self.ask_owns(field))
                            .map(|ask| dimensions::ask::Waiting { ask, exit });
                        (Some((owner, field, text)), ask)
                    }
                    None => (None, None),
                };
                self.dimension_edit = Some(Pending { revision, ready, submitted, ask });
                self.status(cx, "Solving sketch");
                if let Some(waiting) = ask {
                    self.ask_on_worker(cx, waiting.exit);
                }''')
change('ask_input.rs','edit.ask.is_some()','edit.ask().is_some()')
change('dimensions/ask_ends/wait.rs','w.app.dimension_edit.as_mut().unwrap().ask.take().unwrap();','w.app.dimension_edit.as_ref().unwrap().ask().unwrap();')
change('dimensions/ask_ends/wait.rs','    release(&mut w);\n    edit(&mut w, Typed::Value, "44");','    release(&mut w);\n    w.app.ask_said = None;\n    edit(&mut w, Typed::Value, "44");')
