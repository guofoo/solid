import sys
p='/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/crates/engine/src/names/frames/extent/siblings.rs'
T={
 'allowance': ("if section.outline.apart(&moved, 64. * f64::EPSILON * (1. + scale)) {",
               "if section.outline.apart(&moved, 1e-9 * (1. + (z1 - z0).abs() + lift.abs())) {"),
 'unaccounted': ("                    End::Unaccounted => return true,", "                    End::Unaccounted => {}"),
 'given_back': ("                    End::Copy => t[side] = seed_range[side],", "                    End::Copy => {}"),
 'moved': ("            if moved > tol {\n                return true;\n            }", "            let _ = moved;"),
 'later_alone': ("if self == End::Unaccounted && later_alone() {", "if false && self == End::Unaccounted && later_alone() {"),
 'tool': ("one && self.tool_takes_beyond(first.unwrap_or(0), frame, &region, *axis, side, f[side], tol)", "one"),
 'joined_inside': ("            return boundary.trims.iter().any(|(j, ps)| copy_face(*j) && inside(ps));", "            return false && boundary.trims.iter().any(|(j, ps)| copy_face(*j) && inside(ps));"),
 'whole': ("        if self.seed_face_whole(i, seed, frame) {\n            return false;", "        if false && self.seed_face_whole(i, seed, frame) {\n            return false;"),
}
a,b=T[sys.argv[1]]
s=open(p).read()
assert s.count(a)==1, sys.argv[1]
open(p,'w').write(s.replace(a,b))
