git status --short
git -C "$M" status --short
bash "$D/run" final_focus cargo test --release --offline -p makepad-csg-brep-model --lib -- ops::shell_check::tests ::bernstein::
bash "$D/run" engine cargo test --release --offline -p solid-engine --no-fail-fast
bash "$D/run" volumes tools/gate/volumes.sh
git status --short
date
