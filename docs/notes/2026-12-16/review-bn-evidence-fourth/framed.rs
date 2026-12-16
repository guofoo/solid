
#[test]
fn bn_framed_insertion() {
    let mut unequal=Vec::new();
    for sender in [Typed::Size,Typed::Value] {
        let m=fixed(200);
        for all in [true,false] {
            let mut files = Vec::new();
            for held in [false,true] {
                let mut w=distance(&m);
                send(&mut w,sender,"12",held,false);
                w.draw();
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
            if files[0]!=files[1] {unequal.push((sender, all));}
            eprintln!("BN insert {sender:?} all={all} equal={}",files[0]==files[1]);
        }
    }
    assert!(unequal.is_empty(), "disk mismatch for {unequal:?}");
}

#[test]
fn bn_framed_row() {
    let m=fixed(200);
    let mut unequal=Vec::new();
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
            if files[0]!=files[1] {unequal.push((sender, redraw));}
            eprintln!("BN row {sender:?} draw={redraw} equal={}",files[0]==files[1]);
        }
    }
    assert!(unequal.is_empty(), "disk mismatch for {unequal:?}");
}
