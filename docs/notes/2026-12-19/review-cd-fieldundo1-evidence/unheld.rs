
#[test]
fn cd_forms(){
 for form in FORMS{let mut v=form.open();cd_check(&mut v,&format!("{form:?}"),false);}
}
#[test]
fn cd_apply(){
 for form in [Form::RowCount,Form::RowSpacing,Form::RowDirection,Form::RowSecondCount,Form::RowSecondSpacing] {
   let mut v=form.open();
   v.send(key(KeyCode::KeyA,primary(false)));v.send(text(&form.typed(&v.place)));
   form.exit(&mut v);
   let focus=v.cx.has_key_focus(v.input.area());
   let shown=v.input.text();
   let bound=v.app.s.panel_text.edited(v.key);
   if focus{v.undo();}
   eprintln!("CD apply {form:?} focus={focus} shown={shown} edited={bound} after={} status={}",v.input.text(),v.app.status_text());
   let (_,written)=form.written(&mut v);eprintln!("CD apply saved {written}");
 }
}
