Can this be merged: Yes

`sketch3` is clean at `feeb49f0`, with `main` merged through `2a8e7821`. No scope cut.

1. The hidden knob closed fully constrained with four driving lengths. Length 3 resized from 7.5 to 12.5 mm. Tests cover axis relations, oblique angles and arc tangents. The solver blamed the support radius hold added after the rim Distance. It now refuses that redundant Distance and still accepts distances from another point or with a free radius.
2. A Ring drilled six holes. Selecting a copied point and editing Count rebuilt eight in the same Hole. Tests cover shrinking, point Rows and mixed Rings.
3. Single clicks picked the hole point through its label with Marks on and off. Double-clicking edited the covered label. Tests also cover single-clicking an unobstructed label.
4. Wheel tests keep the point under the pointer in front and oblique views.
5. Horizontal and Vertical tests cover immediate line alignment, two-point alignment and the fixed origin.
6. Size tests cover editable typed circles, rectangles and slots, and free clicked sizes.
7. Label double-clicks use queued viewport picks. Outline size edits use the existing queued dimension field.

File version 35 covers the new sketch records. Older sketch and volume checks passed. Shared file `app/src/features.rs` carries point or curve identity for pattern editing.

Demos changed. v0.1.1-checks waits for Save after a race, then passed. v0.5 and v0.30 check duplicate diameters are refused. v0.8 clicks the same width to exercise manual dimensioning. v0.12 double-clicks the covered label. v0.25 and v0.28 edit typed dimensions directly. v0.25 checks Undo groups the circle and diameter.

All release targets built. 41/41 demo runs passed across 33 scripts. Release tests passed 1,821 with 8 ignored. Solver comparison passed 548 with 4 ignored. All 38 volumes matched. Three hidden-window trials passed and quit.
