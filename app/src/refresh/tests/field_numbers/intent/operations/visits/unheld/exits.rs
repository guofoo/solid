//! fieldundo1 round 5 (N-583): the exits the refusals' table did not reach. The edit gate's
//! refusals and the size as Sketch Fillet and Sketch Offset read it are rows of the refusals'
//! table itself (`MORE`). Here: a form that closes after a refusal (law U (e) ends with the form:
//! the text is forgotten and the history broken, so Undo reaches nothing typed before), and the
//! fields of a refused form that the refused visit did not visit (they keep no history across
//! the refusal: law U (a), (g)). Both are made from the forms' lists: each form by its closing
//! exit, each form by the other fields of its form.
use super::*;

impl Form {
    /// The button that closes the field's form, and how the form is opened again.
    fn closing(self) -> Option<&'static [LiveId]> {
        match self {
            Form::RowCount | Form::RowSpacing | Form::RowDirection | Form::RowSecondCount | Form::RowSecondSpacing
                | Form::GateRow | Form::GateRowPicking | Form::GateRing => Some(ids!(copy_cancel)),
            Form::ConflictName => Some(ids!(cancel_conflict)),
            _ => None,
        }
    }

    fn reopen(self, v: &mut Visit) {
        match self {
            Form::ConflictName => {
                v.app.save(&mut v.cx);
                crate::tests::wait_for_file(&mut v.cx, &mut v.app);
                assert!(v.app.ui.view(&v.cx, ids!(save_conflict)).visible(), "the conflict's choices again");
                press(&mut v.app, &mut v.cx, ids!(conflict_save_as));
            }
            Form::GateRowPicking => {
                press(&mut v.app, &mut v.cx, ids!(sketch_row));
                sketch_click(&mut v.app, &mut v.cx, self.pick_at());
            }
            Form::GateRing => {
                let picked = v.app.s.editor.as_ref().unwrap().picked.clone();
                if picked.len() < 2 {
                    let circle = picked.first().copied().unwrap_or(crate::dimensions::Pick::Curve(0));
                    v.app.s.editor.as_mut().unwrap().picked = vec![circle, crate::dimensions::Pick::Datum(solid_model::SketchDatum::Origin)];
                }
                press(&mut v.app, &mut v.cx, ids!(sketch_ring));
            }
            _ => {
                press(&mut v.app, &mut v.cx, ids!(sketch_row));
                if matches!(self, Form::RowSecondCount | Form::RowSecondSpacing) {
                    v.app.ui.check_box(&v.cx, ids!(copy_grid)).set_active(&mut v.cx, true, Animate::No);
                    v.app.document_changed(&mut v.cx);
                }
            }
        }
        v.flush();
        v.settle();
    }

    /// The other fields of the field's form, as the form shows them when it opens.
    fn others(self) -> &'static [Form] {
        match self {
            Form::PatternCount => &[Form::PatternSpacing],
            Form::PatternSpacing => &[Form::PatternCount],
            Form::RowCount => &[Form::RowSpacing, Form::RowDirection],
            Form::RowSpacing => &[Form::RowCount, Form::RowDirection],
            Form::RowDirection => &[Form::RowCount, Form::RowSpacing],
            Form::RowSecondCount => &[Form::RowSecondSpacing],
            Form::RowSecondSpacing => &[Form::RowSecondCount],
            _ => &[],
        }
    }
}

/// A press on another field of the form: its own focus, given as the field's press gives it.
fn press_field(v: &mut Visit, key: LiveId) -> TextInputRef {
    let widget = v.app.ui.widget(&v.cx, &[key]);
    let input = v.app.ui.text_input(&v.cx, &[key]);
    let mut target = UiCheckTarget::new(&mut v.cx);
    target.draw(&mut v.cx, &widget, dvec2(170., 32.));
    v.cx.set_key_focus_from_user(input.area());
    v.flush();
    assert!(v.cx.has_key_focus(input.area()), "{key:?} took the focus");
    input
}

/// One closing cell: the field typed over and given back its text, the draft refused (by the
/// gate the form's own text, which the form gives again when it opens; elsewhere the field's
/// first refusal), the form closed and opened again, back in the field by a press: Cmd+Z
/// changes nothing.
fn closing(form: Form) -> Vec<String> {
    let mut v = form.open();
    let entry = v.input.text();
    let typed = form.typed(&v.place);
    v.send(key(KeyCode::KeyA, primary(false)));
    v.send(text(&typed));
    let refused = if form.gated() { entry.clone() } else { form.refused()[0].to_string() };
    if refused == "taken.solid" { std::fs::write(v.place.join("taken.solid"), "taken").unwrap(); }
    v.send(key(KeyCode::KeyA, primary(false)));
    if refused.is_empty() { v.send(key(KeyCode::Backspace, Default::default())); } else { v.send(text(&refused)); }
    refuse(&mut v, form, form.exits()[0]);
    let status = v.app.status_text();
    let close = form.closing().unwrap();
    press_with_focus(&mut v, close);
    v.settle();
    let closed = v.app.status_text();
    form.reopen(&mut v);
    v.draw();
    back(&mut v, Way::Click);
    let shown = v.input.text();
    v.undo();
    let undone = v.input.text();
    let law = if undone == shown { "holds" } else { "broken" };
    vec![format!("{form:?}"), format!("{close:?}"), format!("{typed:?}"), format!("{refused:?}"), status, closed,
        format!("{shown:?}"), format!("{undone:?}"), law.into()]
}

/// Law U (e) ends with the form (round 5): after a refusal the form closes (its Cancel), and
/// the refused draft goes with it. Made from the forms by their closing exits.
#[test]
fn law_u_e_a_closed_form_takes_its_refused_draft_with_it() {
    let forms: Vec<Form> = FORMS.iter().chain(&MORE).copied().filter(|f| f.closing().is_some()).collect();
    let mut broken = vec![];
    println!("R5C\tform\tclosed by\ttyped first\trefused\tstatus at the refusal\tstatus at the close\tthe field reads, opened again\tCmd+Z back in the field\tlaw (e)");
    for &form in &forms {
        let row = closing(form);
        println!("R5C\t{}", row.join("\t"));
        if row[8] != "holds" { broken.push(row.join(" | ")); }
    }
    eprintln!("LAW-U-E closings: {} cells, {} broken", forms.len(), broken.len());
    assert!(broken.is_empty(), "{broken:#?}");
}

/// One cell of a field the refused visit did not visit: `other` typed in and taken back
/// (Backspace), the focus to `form`'s field by a press, its first refusal by its first exit;
/// back in `other` by a press, Cmd+Z changes nothing, and the form's exit with the entry before
/// writes what the form writes untouched.
fn unvisited(form: Form, other: Form) -> Vec<String> {
    let mut v = form.open();
    if let Some(first) = form.first() {
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text(first));
    }
    let entry = v.input.text();
    let shown = press_field(&mut v, other.key()).text();
    let (typed, at_start) = other.erased();
    let input = v.app.ui.text_input(&v.cx, &[other.key()]);
    let n = if at_start { 0 } else { input.text().len() };
    {
        use a11y_tree::{ActionArg, ActionRequest, ActionResult, Actions, NodeId};
        let request = ActionRequest { req: 0, node: NodeId::widget(input.widget_uid().0), action: Actions::SET_TEXT_SELECTION, arg: ActionArg::Range(n as u32, n as u32) };
        let mut field = input.borrow_mut().unwrap();
        assert_eq!(field.handle_action(&mut v.cx, &request, &mut Scope::empty()), ActionResult::Handled);
    }
    v.send(text(typed));
    for _ in 0..typed.len() {
        v.send(key(KeyCode::Backspace, Default::default()));
    }
    let after = input.text();
    back(&mut v, Way::Click);
    let refused = form.refused()[0];
    if refused == "taken.solid" { std::fs::write(v.place.join("taken.solid"), "taken").unwrap(); }
    v.send(key(KeyCode::KeyA, primary(false)));
    if refused.is_empty() { v.send(key(KeyCode::Backspace, Default::default())); } else { v.send(text(refused)); }
    refuse(&mut v, form, form.exits()[0]);
    let status = v.app.status_text();
    let input = press_field(&mut v, other.key());
    v.undo();
    let undone = input.text();
    back(&mut v, Way::Click);
    v.send(key(KeyCode::KeyA, primary(false)));
    v.send(text(&entry));
    form.exit(&mut v);
    let (_, written) = form.written(&mut v);
    let want = form.wanted(form.first());
    let law = if undone == shown && after == shown && written == want { "holds" } else { "broken" };
    vec![format!("{form:?}"), format!("{other:?}"), format!("{shown:?}"), format!("{typed:?} typed and taken back: {after:?}"),
        format!("{refused:?}"), status, format!("{undone:?}"), written, want, law.into()]
}

/// The fields of a refused form that the refused visit did not visit (round 5): their own
/// visit ended when the focus left them, and the refusal does not give it back (law U (a),
/// (g)). Made from the forms by the other fields of their form.
#[test]
fn law_u_a_a_refusal_keeps_no_other_fields_history() {
    let cells: Vec<(Form, Form)> = FORMS.iter().chain(&MORE).flat_map(|&f| f.others().iter().map(move |&o| (f, o))).collect();
    let mut broken = vec![];
    println!("R5U\tform refused\tother field\tit shows\tits visit\trefused\tstatus\tCmd+Z back in the other field\twritten\twanted\tlaw (a)");
    for &(form, other) in &cells {
        let row = unvisited(form, other);
        println!("R5U\t{}", row.join("\t"));
        if row[9] != "holds" { broken.push(row.join(" | ")); }
    }
    eprintln!("LAW-U-A other fields: {} cells, {} broken", cells.len(), broken.len());
    assert!(broken.is_empty(), "{broken:#?}");
}
