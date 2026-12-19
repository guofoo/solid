    #[test]
    fn bp_review_pending(){
        let dir = crate::tests::temp_place::TempPlace::new("bp-working");
        let path=dir.join("solve.solid");
        std::fs::copy(std::path::PathBuf::from(std::env::var_os("REVIEW").unwrap()).join("large.solid"),&path).unwrap();
        let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
        app.open_from(&mut cx,path.clone());
        crate::tests::wait_for_file(&mut cx,&mut app);
        app.s.doc.rename_row(2,"Base plate").unwrap();
        app.s.doc.rename_row(3,"Ports").unwrap();
        app.document_changed(&mut cx);
        edit_sketch(&mut app,&mut cx);
        app.pick_label(&mut cx,1,false,None);
        commit(&mut app,&mut cx,1,"2.5");
        assert!(app.dimension_edit.is_some());
        app.command(&mut cx,Command::Save);
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some(){
            assert!(std::time::Instant::now()<deadline,"waiting for sketch");
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.replay_deferred_input(&mut cx),1);
        assert!(app.s.file.is_some());
        crate::tests::wait_for_file(&mut cx,&mut app);
        let back=Document::open(&path).unwrap();
        let result=back.item(5).unwrap().pick_names[0].as_ref().unwrap();
        println!("solve {} {}",back.sketch_constraint_name(1,1).unwrap(),result.description);
        assert_eq!(result.description,"edge at Base plate top / Ports at Point 4, copy 3 of Locating lugs (removed) wall");
        assert_eq!(result.removed_repeats.len(),1);
        assert_eq!(back.sketch_constraint_name(1,1).unwrap(),"Diameter 1 = 2.5 mm");
    }
