import pathlib,sys,difflib
p=pathlib.Path(__file__).parent
def make(name,path,old,new):
 s=pathlib.Path(path).read_text()
 assert old in s
 (p/(name+'.diff')).write_text(''.join(difflib.unified_diff(s.splitlines(True),s.replace(old,new).splitlines(True),'a/'+path,'b/'+path)))
make('reach','crates/engine/src/finish.rs','''    if reach[0] > 1e-7 { before = reach[0]; }
    if reach[1] > 1e-7 { after = reach[1]; }
''','')
make('check','crates/engine/src/finish.rs','''    if !blend.rails.iter().all(|rail| rail.complete(result, size)) {
        return Err(crate::finish_refusal::refusal(round, size, None, None));
    }
''','')
make('envelope','crates/engine/src/exact/recipe.rs','''                allowance += super::span::allowance(&chain.ids, &entities, &picked.planes, size, round)
                    .unwrap_or(size * size * chain.info.length);''','''                allowance += size * size * chain.info.length;''')
