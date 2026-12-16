
#[test]
fn bn_four_insertion() {
    for sender in [Typed::Size,Typed::Value] {
        let m=fixed(200);
        for all in [true,false] {
            let mut files = Vec::new();
            for held in [false,true] {
                let mut w=distance(&m);
                send(&mut w,sender,"12",held,false);
                let key=if sender==Typed::Size {live_id!(sketch_size)} else {w.value_key().unwrap()};
                hit(&mut w,&[key]);
                assert_eq!(w.app.dimension_edit.is_some(),held);
                if all {w.key(KeyCode::KeyA,true)}
                w.type_text("40");
                assert_eq!(w.app.dimension_edit.is_some(),held);
                let Trial(seen,bytes)=finish(&mut w,false);
                eprintln!("BN insert {sender:?} all={all} held={held} {seen:?}");
                files.push(bytes);
            }
            eprintln!("BN insert {sender:?} all={all} equal={}",files[0]==files[1]);
        }
    }
}

#[test]
fn bn_four_row() {
    let m=fixed(200);
    for sender in [Typed::Size,Typed::Value] {
        for redraw in [false,true] {
            let mut files=Vec::new();
            for held in [false,true] {
                let mut w=distance(&m);
                send(&mut w,sender,"12",held,false);
                row(&mut w);
                if redraw {w.draw();}
                assert_eq!(w.app.dimension_edit.is_some(),held);
                release(&mut w);
                let middle=observe(&w);
                w.type_text("40");
                let Trial(seen,bytes)=finish(&mut w,false);
                eprintln!("BN row {sender:?} draw={redraw} held={held} {middle:?} {seen:?}");
                files.push(bytes);
            }
            eprintln!("BN row {sender:?} draw={redraw} equal={}",files[0]==files[1]);
        }
    }
}

#[test]
fn bn_four_multiple() {
    let m=fixed(200);
    for sender in [Typed::Size,Typed::Value] {
        for held in [false,true] {
            let mut w=distance(&m);
            send(&mut w,sender,"44",held,false);
            for text in ["40","12"] {
                edit(&mut w,Typed::Size,text);
                follow(&mut w,Tab);
                assert_eq!(w.app.dimension_edit.is_some(),held);
            }
            let Trial(seen,_)=finish(&mut w,false);
            eprintln!("BN multiple {sender:?} held={held} {seen:?}");
        }
    }
}
