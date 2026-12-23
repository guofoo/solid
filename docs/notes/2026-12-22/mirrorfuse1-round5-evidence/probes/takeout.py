# usage: takeout.py NAME  -> applies one take-out in the worktree (original saved by caller)
import sys
W='/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/crates/engine/src/'
T={
 'whole': ('names/frames/extent/siblings.rs', "        if self.seed_face_whole(i, seed, frame) {\n            return false;\n        }", "        if false && self.seed_face_whole(i, seed, frame) {\n            return false;\n        }"),
 'outline-apart': ('names/frames/extent/siblings.rs', "    if section.outline.apart(&moved, tol) {", "    if false && section.outline.apart(&moved, tol) {"),
 'box': ('names/frames/extent/siblings.rs', "            if picked.separate(&b, normal) {", "            if false && picked.separate(&b, normal) {"),
 'range-apart': ('names/frames/extent/siblings.rs', "    if a.min(b) > z1 + tol || a.max(b) < z0 - tol {", "    if false && (a.min(b) > z1 + tol || a.max(b) < z0 - tol) {"),
 'arcs': ('names/frames/extent/siblings.rs', "                Relation::Arc(arc) if normal.is_none() => arcs.push(arc),", "                Relation::Arc(_) if normal.is_none() => crossed = true,"),
 'full-height': ('names/frames/extent/siblings.rs', "                    full_height &= tall;", "                    full_height &= tall && false;"),
 'kept': ('names/frames/extent/siblings.rs', "&& !self.measure_kept(i, name, tol, full_height)", "&& !(false && self.measure_kept(i, name, tol, full_height))"),
 'clearance': ('sketch/apart.rs', "|| clearance(e, f) <= gap", "|| clearance(e, f) < -gap"),
 'flat-side': ('names/frames/extent.rs', "                seed.flat_side((axes, origin), n, sub(boundary.centroid, origin))?", "                { let _ = seed.flat_side((axes, origin), n, sub(boundary.centroid, origin)); return None }"),
}
f,a,b=T[sys.argv[1]]
s=open(W+f).read()
assert s.count(a)==1, sys.argv[1]
open(W+f,'w').write(s.replace(a,b))
print(f)
