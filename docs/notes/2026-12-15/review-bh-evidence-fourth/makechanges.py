import difflib,os,subprocess
from pathlib import Path
s=Path(os.environ['S'])
def make(name,edits):
    texts={}
    for path,old,new in edits:
        f=Path(path)
        t=texts.setdefault(f,f.read_text())
        assert t.count(old)==1,(name,old,t.count(old))
        texts[f]=t.replace(old,new)
    d=''.join(''.join(difflib.unified_diff(f.read_text().splitlines(True),t.splitlines(True),'a/'+str(f),'b/'+str(f))) for f,t in texts.items())
    dest=s/(name+'.diff')
    dest.write_text(d)
    subprocess.run(['git','apply','--check',dest],cwd=s/'private',check=True)
def appfile(n):return 'app/src/'+n+'.rs'
cmd=appfile('commands')
close=appfile('close_prompt')
defer=appfile('deferred_input')
reply=appfile('replies')
view='crates/viewport/src/view/drag.rs'
make('door',[(cmd,'if refused { FieldCommit::Refused } else if ended','if refused { FieldCommit::Nothing } else if ended'),(cmd,'return self.hold_field_exits(cx, actions);','return match self.hold_field_exits(cx, actions) { FieldCommit::Refused => FieldCommit::Nothing, other => other };')])
make('dropped',[(close,'''if (cx.key_focus_takes_text() || self.field_in_hand(cx).is_some())
            && self.commit_fields(cx, None) == crate::commands::FieldCommit::Refused { return false; }''','''if cx.key_focus_takes_text() || self.field_in_hand(cx).is_some() {
            let _ = self.commit_fields(cx, None);
        }''')])
make('dialog',[(reply,'''        if self.refuse_field_in_hand(cx) {
            return Some(false);
        }
''','')])
make('held',[(defer,'''        if !fields_done && self.refuse_field_entry(cx, actions) {
            return;
        }
''',''),(defer,'''            if self.refuse_typed_exit(cx, key, field, &exit, &shown) {
                refused = true;
                continue;
            }
''','')])
make('replay',[(defer,'''        if self.refuse_typed_exit(cx, key, field, &exit, &shown) {
            return;
        }
''','')])
make('count',[(view,'    before: Option<(Option<(f64, Vec2d)>, u32)>,','    before: Option<(Option<(f64, Vec2d)>, u32)>,\n    local: u32,'),(view,'        self.count == 2','''        self.local = if self.count == 1 { 1 } else { self.local + 1 };
        self.local == 2'''),(view,'''        if let Some((last, count)) = self.before.take() {
            self.last = last;
            self.count = count;
        }''','        self.local = 0;'),(view,'        self.count\n    }','        self.local\n    }')])
model='crates/model/src/document/sketch/loops.rs'
t=Path(model).read_text()
make('order',[(model,t[t.index('            if ordered && seed.rectangle {'):t.index('            if let (Some(p), Outline::Rect',t.index('if ordered && seed.rectangle'))],'')])
make('instrument',[
(appfile('main'),'''        self.input_scope(cx, |app, cx| app.actions_or_resume_input(cx, actions));''','''        static USED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let simulate = std::env::var_os("BH_QUEUE").is_some() &&
            self.s.shown_fields.iter().any(|(key, _, _)|self.ui.text_input(cx, &[*key]).returned(actions).is_some_and(|(v,_)|v=="14")) &&
            !USED.swap(true,std::sync::atomic::Ordering::SeqCst);
        if simulate {
            eprintln!("BH hold before widget Return, unchecked {:?}",self.s.unchecked_editor());
            self.hold_input_until_edit_answers();
            assert!(self.hold_input(deferred_input::After::Command(Command::Undo)));
        }
        self.input_scope(cx, |app, cx| app.actions_or_resume_input(cx, actions));
        if simulate {
            eprintln!("BH end hold");
            self.service_waited_edit(cx);
            self.replay_deferred_input(cx);
        }'''),
(defer,'''            held |= self.hold_input(After::Field(owner, key, field, exit));''','''            eprintln!("BH queued field value {:?} unchecked {:?}",input.text(),self.s.unchecked_editor());
            held |= self.hold_input(After::Field(owner, key, field, exit));'''),
(defer,'''            After::Field(owner, key, field, exit) => {
                self.apply_deferred_field(cx, owner, key, field, exit)
            }''','''            After::Field(owner, key, field, exit) => {
                eprintln!("BH replay field unchecked {:?}",self.s.unchecked_editor());
                self.apply_deferred_field(cx, owner, key, field, exit);
                eprintln!("BH replay result {:?} text {:?}",self.status_text(),self.ui.text_input(cx,&[key]).text());
            }'''),
(defer,'''            After::Command(command) => {
                self.command(cx, command);
            }''','''            After::Command(command) => {
                self.command(cx, command);
                eprintln!("BH after command {:?} unchecked {:?}",self.status_text(),self.s.unchecked_editor());
            }'''),
(view,'        self.last_press = Some(second);','''        eprintln!("BH press {at:?} {time:?} double={second}");
        self.last_press = Some(second);'''),
(view,'''                    if double { label = previous; }''','''                    eprintln!("BH pick previous={previous:?} actual={label:?} count_double={} dispatch_double={double}", self.double_press);
                    if double { label = previous; }'''),
(view,'            self.last = last;','''            eprintln!("BH forget to {count} {last:?}");
            self.last = last;''')])
