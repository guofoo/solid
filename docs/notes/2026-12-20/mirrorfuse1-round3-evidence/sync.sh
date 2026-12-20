set -eu
for f in crates/engine/src/{bindings,hole_placement,names/frames,names/frames/extent,radial_hole}.rs crates/model/tests/{copy_frames,copy_frames/extents}.rs;do
 mkdir -p "$D/head9/${f%/*}"
 if ! diff -q "$f" "$D/head9/$f" >/dev/null 2>&1;then cp "$f" "$D/head9/$f";fi
done
