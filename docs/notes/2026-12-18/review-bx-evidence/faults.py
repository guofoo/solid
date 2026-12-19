import sys
name=sys.argv[1]
L="crates/engine/src/exact/recipe/loft.rs"; R="crates/engine/src/exact/recipe.rs"
A="axis[1].atan2(axis[0]).to_degrees())"
edits={
 "F1_sign":(L,A,"-axis[1].atan2(axis[0]).to_degrees())"),
 "F2_dropped":(L,A,"0.)"),
 "F3_swapped":(L,A,"axis[0].atan2(axis[1]).to_degrees())"),
 "F4_xz_only":(R,"let rotate = crate::plane_axes(plane).2.map(|x| x * turn);","let rotate = crate::plane_axes(plane).2.map(|x| x * if plane == crate::Plane::Xz { -turn } else { turn });"),
 "F5_below_only":(L,A,"if height < 0. { -axis[1].atan2(axis[0]).to_degrees() } else { axis[1].atan2(axis[0]).to_degrees() })"),
 "F6_yz_only":(R,"let rotate = crate::plane_axes(plane).2.map(|x| x * turn);","let rotate = crate::plane_axes(plane).2.map(|x| x * if plane == crate::Plane::Yz { -turn } else { turn });"),
 "F7_world_z":(R,"let rotate = crate::plane_axes(plane).2.map(|x| x * turn);","let rotate = [0., 0., turn];"),
}
f,old,new=edits[name]
s=open(f).read()
assert s.count(old)==1,(name,s.count(old))
open(f,"w").write(s.replace(old,new))
print("applied",name,"to",f)
