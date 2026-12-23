#!/usr/bin/env python3
# usage: takeout.py <worktree> <name>   (applies one take-out; restore with git checkout -- <file>)
import sys
wt, name = sys.argv[1], sys.argv[2]
E = "crates/engine/src/"
T = {
 "A": (E+"shell/mitres/layers.rs",
       "let m = offset(&planes, &local, t, stop)\n                .or_else(|| seam::flush(&planes, &local, t))",
       "let m = seam::flush(&planes, &local, t)"),
 "B": (E+"shell/mitres/layers.rs",
       "let m = offset(&planes, &local, t, stop)\n                .or_else(|| seam::flush(&planes, &local, t))",
       "let m = offset(&planes, &local, t, stop)"),
 "Bapex": (E+"shell/mitres.rs",
       "    if ids.len() != 4 {\n        return None;\n    }",
       "    if ids.len() != 4 || true {\n        return None;\n    }"),
 "C": (E+"shell/mitres/layers.rs",
       "\n                .or_else(|| prism::prism(&planes, &local, removed, t, stop));",
       ";"),
 "D": (E+"shell/mitres.rs",
       "        if f.shift == 0. {\n            continue;\n        }\n        let mut neighbours",
       "        if !supports[i] || f.shift == 0. {\n            continue;\n        }\n        let mut neighbours"),
 "Aeq": (E+"shell/mitres/layers.rs",
       "if to >= from || (a.to - (to - t)).abs() > EPS {",
       "if to >= from {"),
 "Bconc": (E+"shell/mitres.rs",
       "            if ids.iter().all(|&j| {\n                faces[j].height(p).abs() < EPS && (faces[j].height(q) + faces[j].shift).abs() < EPS\n            }) {",
       "            if ids.iter().all(|&j| {\n                faces[j].height(p).abs() < EPS && (faces[j].height(q) + faces[j].shift).abs() < EPS\n            }) || true {"),
 "Cclosed": (E+"shell/mitres/layers/prism.rs",
       "        if vertical.iter().any(|f| f.shift == 0.) {\n            return None;\n        }\n",
       ""),
 "Dbound": (E+"shell/mitres.rs",
       "if limit <= -f.shift {",
       "if limit <= -f.shift || true {"),
 "distinct": (E+"shell/mitres.rs",
       "            .any(|&k| faces[j].normal.cross(faces[k].normal).length_sq() < 1e-12)",
       "            .any(|&k| faces[j].normal.cross(faces[k].normal).length_sq() < 1e-12 && false)"),
 "limit": (E+"shell/mitres/placed.rs",
       "    let Offset::Section(out) = cutter(&stock, t, &opened, stop)? else {\n        return None;\n    };",
       "    let (Offset::Section(out) | Offset::Cavity(out)) = cutter(&stock, t, &opened, stop)? else {\n        return None;\n    };"),
 "late": (E+"mesh_engine.rs",
       "                    Construction::Unverified(_) => return Err(crate::shell::unverified_corners()),",
       "                    Construction::Unverified(_) => crate::shell::placement_spread(&mesh),"),
}
f, old, new = T[name]
p = wt + "/" + f
s = open(p).read()
n = s.count(old)
if n != 1:
    print(f"{name}: expected 1 match in {f}, found {n}"); sys.exit(2)
import os
if not os.environ.get("DRY"): open(p, "w").write(s.replace(old, new))
print(f"{name}: applied to {f}")
