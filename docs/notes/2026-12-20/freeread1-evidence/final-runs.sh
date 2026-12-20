errors=0
/bin/bash "$D/run.sh" guards tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: || errors=1
/bin/bash "$D/run.sh" editor editor_entry:: || errors=1
/bin/bash "$D/run.sh" refresh refresh:: || errors=1
exit $errors
