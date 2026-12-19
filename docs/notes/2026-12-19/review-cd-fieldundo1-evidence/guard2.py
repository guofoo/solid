from takeouts import *
binary=re.search(r'Running unittests src/main.rs \((.*?)\)',(root/'refused.log').read_text())[1]
layout=Path('app/src/layout.rs'); original=layout.read_text()
for tag,template,addition,extra in [
 ('chain','let CDBox = Field{}','derived_cd := CDBox{}',''),
 ('control','let CDBox = TextInput{}','direct_cd := CDBox{}',''),
 ('runtime','','','fn append(view:&mut View, input: WidgetRef, n: usize) { view.children.push((LiveId::from_str(&format!("extra_{}",n)),input)); }'),
 ('unrelated','','unrelated_cd := Field{}','fn other(app:&mut App,cx:&mut Cx){ app.show_field(cx,ids!(name),Field::Name,String::new()); let _=live_id!(unrelated_cd); }')]:
    try:
        s2=original.replace('    let Row = View{',f'    {template}\n    let Row = View{{').replace('sketch_size := TextInput{',addition+'\n                            sketch_size := TextInput{')+'\n'+extra
        layout.write_text(s2)
        r=sp.run(['tools/gate/cargo-runner.sh',binary,guard,'--nocapture'],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        print(tag,r.returncode,[l for l in r.stdout.splitlines() if 'neither' in l or 'LAW-U-G' in l or 'test result:' in l])
    finally:layout.write_text(original)
