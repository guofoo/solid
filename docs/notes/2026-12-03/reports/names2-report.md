Can this be merged: Yes

The fins’ base top and the slot floor became one face. The kernel retained both contributors, but the engine required exactly one to name the face. The mirrored ear’s outer face likewise merged with the base side. Its missing name left the pin rim without its second face. Sketch on Face then created a fixed sketch. The designer’s saved clevis sketch was at x = 20 mm despite the “Right (YZ)” label.

For ARCHITECTURE.md, a merged plane inherits its oldest unambiguous stock face. Copies retain the seed and each repeat. An edge uses its two faces, including the hole wall for a rim. Named borders distinguish split pieces. If they rejoin, a sketch picked on one asks for a fresh pick. A sketch attached before the split continues following their common plane.

The fins now read “the top of Extrude 1”. The merged outer ear reads “the side of Extrude 1 along Line 4”. The inner ear reads “the end of Extrude 2, copy 2 of Mirror 1”. Patterning it adds “copy 2 of Linear Pattern 1”.

On the hidden window the fins’ boss stayed on its base at 80 mm. Widening the clevis from 40 to 46 mm and raising the ear from 35 to 45 mm kept the pin concentric and moved its sketch to x = −23 mm. Regression tests followed both chamfered rims, the ear-root fillet and a hole located from two edges. [Fins](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/names2/frames/fins-after-resize.png) · [Clevis](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/names2/frames/clevis-support-after-resize.png)

Triangle-only faces and indistinguishable pieces or rims cannot supply a lasting reference. Sketch on Face explains the refusal and creates nothing. Old point-only picks need a fresh pick to gain a name. Version 36 is written only for a sketch or reference plane bound to a split piece. No vendor changes.

Release suite: 1,845 passed, 0 failed, 8 ignored. All 41 required demo runs passed after updating v0.22’s obsolete fixed-sketch expectation. All 38 recorded volumes matched.
