#!/bin/bash
set -u
testfile=crates/engine/tests/shellexact1.rs
digitsfile=crates/engine/src/digits.rs
exactfile=crates/engine/src/exact.rs
/bin/cp "$BRANCH/$testfile" "$testfile"
/bin/cat >> "$testfile" <<'RS'

#[test]
fn ca_unwind() {
    let r = std::panic::catch_unwind(|| {
        let _guard=PromoteGuard::set(false);
        assert!(PROMOTE_LOCK.try_lock().is_err());
        panic!("forced unwind");
    });
    assert!(r.is_err());
    let s=PromoteGuard::set(true);
    assert!(s.previous);
    assert!(PROMOTE_LOCK.is_poisoned());
    drop(s);
    let g=PromoteGuard::set(false);
    assert!(g.previous);
}
RS
/bin/bash "$REVIEW/run.sh" unwind test --offline --release -p solid-engine --test shellexact1 -- ca_unwind --nocapture
/bin/cp "$BRANCH/$testfile" "$testfile"
OFF=1 /bin/bash "$REVIEW/run.sh" without1 test --offline --release -p solid-engine --test shellexact1
/usr/bin/sed -i '' 's/\&properties.non_plane_flat_faces,/\&Default::default(),/;s/face.normal.is_some() \&\& !properties.non_plane_flat_faces.contains(\&face.id)/face.normal.is_some()/' "$exactfile"
OFF=1 /bin/bash "$REVIEW/run.sh" without2 test --offline --release -p solid-engine --test shellexact1 -- table_2
/bin/cp "$BRANCH/$exactfile" "$exactfile"
/usr/bin/sed -i '' 's/\.unwrap_or(ASSUMED_FIT)/.unwrap_or(0.)/' "$digitsfile"
/bin/bash "$REVIEW/run.sh" without3 test --offline --release -p solid-engine --lib -- non_plane_flat_face_uses
/bin/cp "$BRANCH/$digitsfile" "$digitsfile"
/bin/bash "$REVIEW/run.sh" restored test --offline --release -p solid-engine --test shellexact1
