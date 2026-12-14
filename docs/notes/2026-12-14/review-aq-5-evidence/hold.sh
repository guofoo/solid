set -eu
source "$(dirname "$0")/env";cd "$V/private"; export CARGO_TARGET_DIR="$V/private/target"
f=app/src/features/shown_tests.rs
trap 'cp "$P/$f" "$f";python3 -I "$V/mutate.py" restore' EXIT
cat >> "$f" <<'RS'
#[test]
fn readzero(){
 for n in ["retrace","both"] {
 let d=Document::open(&std::path::PathBuf::from(std::env::var("V").unwrap()).join(format!("windows/old-zero-{n}/zero-{n}.solid"))).unwrap();
 let s=State::with_document(d);let p=s.doc.profile_of(1).unwrap();
 let t=s.measure_readout(s.doc.item(1).unwrap()).numbers.unwrap();
 println!("{n} area={:?} read={:?} warning={:?} text={t}",solid_engine::sketch_mesh(&p,solid_engine::Plane::Xy).unwrap().area,read_warning(&p),extrude_warning(&p));
 assert_eq!(t,"Two sides of the outline overlap: Extrude will refuse this sketch");
 }}
RS
rrun readgreen cargo test --release --offline -p solid --bin solid -- readzero --nocapture
python3 -I "$V/mutate.py" readout
rrun readred cargo test --release --offline -p solid --bin solid -- features::shown_tests tests::zero_callers --nocapture || :
