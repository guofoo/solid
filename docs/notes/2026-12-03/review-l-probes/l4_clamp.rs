
/// L4: the clamp by hand figures, and one rim taken out, Finish, put back, Finish.
#[test]
fn l4_clamp_two_finishes() {
    for (r, d) in [(10.0, 20.0), (12.0, 24.0)] {
        let text = include_str!("clamp.solid")
            .replace(r#""type": "circle", "center": 1, "radius": 10.0"#, &format!(r#""type": "circle", "center": 1, "radius": {r:.1}"#))
            .replace(r#""type": "diameter", "curve": 1, "value": 20.0"#, &format!(r#""type": "diameter", "curve": 1, "value": {d:.1}"#));
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = solid_model::Document::from_json(&text).unwrap();
        let (input, chamfer) = (11, 12);
        let vin = volume(&app.s.doc, input);
        let vch = volume(&app.s.doc, chamfer);
        let rim = |r: f64| { let n = 200000; let f = |p: f64| (1. - (p - r)) * p * (1. / p).asin(); let h = 1. / n as f64;
            let mut s = f(r) + f(r + 1.); for i in 1..n { s += if i % 2 == 1 { 4. } else { 2. } * f(r + i as f64 * h); }
            PI * (r + 1. / 3.) - 2. * s * h / 3. };
        println!("L4 r={r} input={vin:.6} chamfer={vch:.6} removed={:.6} hand two rims={:.6}", vin - vch, 2. * rim(r));
        let j0 = app.s.doc.to_json();
        let exact = MeshEngine::new().build(&app.s.doc.tagged_solid_of(input).unwrap()).unwrap();
        app.s.accept_body(input, Ok(exact.clone()));
        app.s.selection = vec![chamfer];
        app.command(&mut cx, Command::EditEdges);
        println!("L4 r={r} enter: {} | {}", status(&app, &cx), count(&app, &cx));
        let rim_hit = app.s.picks[0];
        app.command(&mut cx, Command::Part(Some(rim_hit), false));
        println!("L4 r={r} out: {}", status(&app, &cx));
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        let v1 = volume(&app.s.doc, chamfer);
        println!("L4 r={r} after 1st finish: {} | v={v1:.6} removed={:.6} hand one rim={:.6}", status(&app, &cx), vin - v1, rim(r));
        app.s.accept_body(input, Ok(exact.clone()));
        app.s.selection = vec![chamfer];
        app.command(&mut cx, Command::EditEdges);
        println!("L4 r={r} re-enter: {} | {}", status(&app, &cx), count(&app, &cx));
        app.command(&mut cx, Command::Part(Some(rim_hit), false));
        println!("L4 r={r} back: {}", status(&app, &cx));
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        let v2 = volume(&app.s.doc, chamfer);
        println!("L4 r={r} after 2nd finish: {} | v={v2:.6} same as before={} bytes same={} | {}", status(&app, &cx), close(v2, vch), app.s.doc.to_json() == j0, l_desc(&app.s.doc, chamfer));
        if app.s.doc.to_json() != j0 { println!("L4 r={r} orig {}", l_desc(&solid_model::Document::from_json(&j0).unwrap(), chamfer)); }
    }
}
