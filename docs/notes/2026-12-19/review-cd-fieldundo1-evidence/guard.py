from takeouts import *
binary=re.search(r'Running unittests src/main.rs \((.*?)\)',(root/'probe-head.log').read_text())[1]
extra=Path('app/src/cdguard.rs')
assert not extra.exists()
try:
 for label,content in [
  ('other_file','other_cd := TextInput{}'),
  ('nested','inner := View{ inner_cd := Field{} }'),
  ('direct_alias','let CDBox = TextInput{} alias_cd := CDBox{}'),
  ('derived','let CDBox = Field{} derived_cd := CDBox{}'),
  ('qualified','qualified_cd := mod.widgets.TextInput{}'),
  ('runtime','let name = "cd_runtime" let spec = TextInput{}'),
  ('duplicate','inner := View{ name := Field{} }'),
  ('unrelated','unrelated_cd := Field{}'),
  ('anonymous','View{ TextInput{} }')]:
    text='script_mod! { use mod.widgets.* '+content+' }'
    if label=='unrelated':text+='\nfn paint(){ self.show_field(cx,ids!(name),field,text); let id=live_id!(unrelated_cd); }'
    extra.write_text(text)
    r=sp.run([binary,guard,'--nocapture'],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    print(label,r.returncode,text,[l for l in r.stdout.splitlines() if 'neither' in l or 'LAW-U-G' in l or 'test result:' in l])
finally:extra.unlink()
