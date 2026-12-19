from cuts import *
assert P.cwd()==P(os.environ['A']) and not os.getenv('CARGO_TARGET_DIR')
root=os.environ['ROOT']
paths={'save':'save_hand.rs','dim':'dimension_edit.rs','commands':'commands.rs','ask':'dimensions/ask_ends.rs','table':'dimensions/ask_ends/wait/press/input/senders.rs','door':'editor_entry/tests/transition.rs'}
files={k:'app/src/'+v for k,v in paths.items()}
orig={k:call('git','-C',root,'show','c4554fb6:'+f)for k,f in files.items()}
def verify():
 for k,f in files.items():assert P(f).read_text()==orig[k],f
def rep(k,old,new):
 assert orig[k].count(old)==1,(k,old)
 return orig[k].replace(old,new)
def plan(tag):
 if tag=='noowner':
  flag='dimensions::ask::WorkerExit::Blur(dimensions::ask::AskEnd::TakenBySave)'
  return {'save':rep('save','dimensions::ask::WorkerExit::Independent',flag),'dim':rep('dim','&& self.ask_owns(field))','&& self.ask_owns(field) && !matches!(exit, '+flag+'))')},'input::senders::bn_seven_save'
 if tag=='sixth':
  return {'save':orig['save']+'''
impl App {
    fn bn_unlisted(&mut self, cx: &mut Cx, key: LiveId, id: ItemId, field: Field, exit: &FieldExit) -> bool {
        self.enter_field(cx,key,id,field,exit,dimensions::ask::WorkerExit::Independent)
    }
}
'''},'tests::sources::senders::every_dimension_sender'
 if tag=='norecord':
  return {'commands':rep('commands','if typed && !self.s.panel_text.edited(key) {','if typed && !asking && !self.s.panel_text.edited(key) {')},'untouched_ask_preserves_the_stored_digits_on_disk'
 if tag=='norecord2':
  return {'commands':rep('commands','if typed && !self.s.panel_text.edited(key) {','if typed && (!asking || shown == "0") && !self.s.panel_text.edited(key) {')},'untouched_ask_preserves_the_stored_digits_on_disk'
 if tag.startswith('numbers'):
  return {'ask':orig['ask']+(D/(tag+'.rs')).read_text()},'bn8_numbers'
 if tag=='menu':
  code=orig['table'].split('#[test]\nfn bn_seven_save()')[1].split('#[test]')[0]
  code=code.replace('fixed(64)','fixed(200)').replace('for route in [Save, Shortcut]','for route in ["menu"]').replace('follow(&mut w, route);','assert!(w.app.command(&mut w.cx, crate::Command::Save));').replace('report("BN seven Save", 8','report("BN8 menu", 4')
  return {'table':orig['table']+'\n#[test]\nfn bn8_menu()'+code.strip()+'\n'},'bn8_menu'
 if tag=='bysize':
  s=orig["table"]
  code=s.split('fn start(m:')[1].split('fn delivered(')[0].replace("edit(&mut w, Typed::Value, sent);","edit(&mut w, Typed::Size, sent);")
  table=s.split('fn sender_table(')[1].replace('sender_table(', 'sender_table_size(').replace('start(&m, route','start_size(&m, route').replace('fn field_exits()', 'fn bn8_size_exits()').replace('fn saves()', 'fn bn8_size_saves()').replace('fn held()', 'fn bn8_size_held()').replace('fn replies()', 'fn bn8_size_replies()')
  return {'table':s+'\nfn start_size(m:'+code+'fn sender_table_size('+table},'bn8_size_'
 if tag=='entrysave':
  old='            eprintln!("T document view'
  code=orig['door'].split('fn two_presses_in_the_document_view()')[1].split('#[test]')[0]
  text='''
            if target=="label" && change=="same" {
                let place=crate::tests::temp_place::TempPlace::new("bn-eight-label");
                let path=place.join("guide.solid");
                app.s.path=Some(path.clone());
                assert!(app.command(&mut cx,Command::Save));
                crate::tests::wait_for_file(&mut cx,&mut app);
                let raw=std::fs::read_to_string(path).unwrap();
                let disk=Document::from_json(&raw).unwrap();
                eprintln!("BN8 entry {expected} {:?}",raw.split("constraints").filter_map(|s|s.split_once("length").map(|(_,x)|x.chars().take(90).collect::<String>())).collect::<Vec<_>>());
                assert_eq!(disk.to_json(),original);
            }
'''
  code=code.replace('            cells += 1;',text+'            cells += 1;')
  assert 'BN8 entry' in code
  return {'door':orig['door']+'\n#[test]\nfn bn8_entry_save()'+code.strip()+'\n'},'bn8_entry_save'
for tag in sys.argv[1:]:
 verify()
 if tag=='norecord2' and 'saved Some(12.345679)' in (D/'norecord.out').read_text():continue
 new,filters=plan(tag)
 diff=''.join(''.join(difflib.unified_diff(orig[k].splitlines(True),value.splitlines(True),'a/'+files[k],'b/'+files[k]))for k,value in new.items())
 f=str(D/(tag+'.diff'));P(f).write_text(diff)
 call('git','apply','--check',f);call('git','apply',f)
 try:
  rc,out,cells=timed(tag,['cargo','test','--release','--offline','-p','solid','--',*filters.split(),'--nocapture'])
 finally:
  call('git','apply','-R',f)
  verify()
  print('restored',tag)
