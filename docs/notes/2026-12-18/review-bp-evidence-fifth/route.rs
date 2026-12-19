#[test]
fn bp_review_prompt_and_conflict(){
    let dir = crate::tests::temp_place::TempPlace::new("bp-prompt");
    for close in [true,false] {
        let path = dir.join(if close {"close.solid"} else {"start.solid"});
        let other = dir.join("held.solid");
        std::fs::copy(std::path::PathBuf::from(std::env::var_os("REVIEW").unwrap()).join("rename/saved.solid"),&path).unwrap();
        let (mut cx,mut app)=widget_tree_without_a_window();
        app.open_from(&mut cx,path.clone());
        wait_for_file(&mut cx,&mut app);
        app.s.doc.rename_row(2,"Base plate").unwrap();
        app.s.doc.rename_row(3,"Ports").unwrap();
        app.document_changed(&mut cx);
        let expected="edge at Base plate top / Ports at Point 4, copy 3 of Locating lugs (removed) wall";
        let name=&app.s.doc.item(5).unwrap().pick_names[0].as_ref().unwrap();
        assert_eq!(app.s.doc.pick_description(name),expected);
        assert_ne!(name.description,expected);
        let file=if close {
            assert!(!app.request_window_close(&mut cx));
            assert!(app.ui.view(&cx,ids!(close_prompt)).visible());
            press(&mut cx,&mut app,ids!(close_save));
            wait_for_file(&mut cx,&mut app);
            assert!(app.clean_close);path
        } else {
            Document::new().save(&other).unwrap();
            let disk::OpenClaim::Held(_held)=disk::claim(&other,None,false).unwrap() else {panic!()};
            save_reply(&mut cx,&mut app,other.clone());
            assert_eq!(app.ui.button(&cx,ids!(open_anyway)).text(),"Save Anyway");
            assert!(app.ui.view(&cx,ids!(open_conflict)).visible());
            press(&mut cx,&mut app,ids!(open_anyway));
            wait_for_file(&mut cx,&mut app);
            other
        };
        let back=Document::open(&file).unwrap();
        let result=back.item(5).unwrap().pick_names[0].as_ref().unwrap();
        assert_eq!(result.description,expected);
        assert_eq!(result.removed_repeats.len(),1);
        println!("prompt close={close} {}",result.description);
    }
}
