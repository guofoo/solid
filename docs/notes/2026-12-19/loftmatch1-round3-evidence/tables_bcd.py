import sys, collections
R = sys.argv[1]
def rows(f):
    r = {}; faces = collections.defaultdict(list)
    for l in open(f):
        a = l.rstrip('\n').split('\t')
        if a[0] == 'ROW': r[a[1]] = dict(x.split('=', 1) for x in a[2:] if '=' in x) if not a[2].startswith('ERROR') else {'error': a[2]}
        elif a[0] == 'FACE': faces[a[1]].append(a[3] + ' ' + a[4])
    return r, faces
A, FA = rows(f'{R}/faces_stage2.log'); B, FB = rows(f'{R}/faces_branch.log')
hand = {'tiny': 3386.666667, 'P100x4_2x2_0-aux': 3388.666667, 'tilt-hole': 14998.429204}
def holds(r, h):
    if 'error' in r: return 'refused', 'refused'
    sh, er, st = float(r['shown']), float(r['err']), float(r['step'])
    w = round(float(r['written']) / st) * st
    return str(abs(w - h) <= st + 1e-8), str(abs(sh - h) <= er + 1e-8)
with open(f'{R}/round3_shown.tsv', 'w') as o:
    o.write('''# round3_shown.tsv: review CC items 2 and 3 (law J (d)): three last answers out of their step.
# Built by: crates/model/tests/zz_r3_open.rs (a probe, not kept) on stage 2 (6ac97f5b, private copy) and on loftmatch1's
# working tree; the display's own answer (DisplayWorker final), its patch reading (FACE: flat with its normal, or curved,
# and its area: the input the display's doubt is computed from), and the 188 cases of review CC's own harness (review.rs,
# compare.py, unchanged) on both.
#
# Cause, found first (no source kept until it was):
#  tiny, P100x4_2x2_0-aux: the 2 x 2 top end meets the steep end faces at 22.2 degrees, under display.rs's CREASE_DEG (30);
#   faces.rs's flat_patches finds the end's patch too small beside the big smooth side (FLAT_AREA_RATIO 8) and reads it as
#   curved (stage 2 face 5: "curved area=4.0"), so the display adds 0.258 mm3 with a doubt of 0.015. The mesh is right
#   (3386.666665). The input the display already has: topology::PLANAR, a triangle tag it reads as "a known plane"
#   (faces.rs, and display.rs line 73: a PLANAR triangle keeps its own normal). The Loft now tags the triangles it knows
#   are flat: both ends when every section is straight, and every piece of side between two parallel lines.
#   Under it the end reads "flat 0,0,1 area=4.0" and the display adds nothing.
#  tilt-hole: the -Y side, turned 1e-5 degrees, twists by about 1e-6 mm, which the display reads as flat (under faces.rs's
#   PLANE_DISTANCE_MM 1e-5), so no doubt covers it; two triangles per cell of a twisted ruled surface miss a twelfth of
#   the cell's twist times its area, here 0.0008 mm3 under (mesh 14998.430397 against 14998.431197 for the bare Loft
#   with the Hole's own figure). The Hole's correction is right (-0.001992 against -0.001993 by hand). The repair is in
#   the Loft's own lowering (sections.rs), no display input at all: a piece that twists so little that its two triangles
#   stand off each other by less than 1e-5 mm is cut into an even number of bands with the cells' diagonals turn about
#   (equal and opposite misses); any other twisted piece is four triangles round each cell's middle (no first-order miss).
#  Neither repair is in digits.rs or display.rs; neither file is changed.
#
# GO ON only if such an input exists outside digits.rs/display.rs, every final written figure of the 188 and of the three
# parts holds, and none of the 187 that hold today is lost.
# RESULT: held. The three parts' written figures and doubts hold (below). Of the 188 cases (final and preview), the
# written figure holds on 188 of 188 (stage 2: 187 final), the doubt on 187 of 188 (circles misses on stage 2, branch
# and main alike: the old joining of unlike outlines, not this item). None of the 187 is lost. Of the reviewer's 237 parts,
# none newly fails to build; the ten finish files now build (item 1).
#
part\tbuild\tmesh\tshown\tdoubt\tstep\twritten\thand\twritten_holds\tdoubt_holds\tfaces (the display's patch reading)
''')
    for k in ['tiny', 'P100x4_2x2_0-aux', 'tilt-hole']:
        for lab, T, F in [('stage2', A, FA), ('round3', B, FB)]:
            r = T[k]; wh, dh = holds(r, hand[k]); st = float(r['step'])
            w = round(float(r['written']) / st) * st
            o.write(f"{k}\t{lab}\t{r['volume']}\t{r['shown']}\t{r['err']}\t{r['step']}\t{w:.{max(0, round(-__import__('math').log10(st)))}f}\t{hand[k]}\t{wh}\t{dh}\t{'; '.join(F[k])}\n")
    o.write('#\n# The 188 cases of review CC (case, view, hand, then for main / round 3: mesh, written, step, written holds, doubt holds)\n')
    o.write('case\tview\thand\tmain_mesh\tmain_written\tmain_step\tmain_holds\tmain_doubt\tr3_mesh\tr3_written\tr3_step\tr3_holds\tr3_doubt\n')
    for l in list(open(f'{R}/cc/cmp_f/measure.tsv'))[1:]:
        a = l.rstrip('\n').split('\t')
        o.write('\t'.join([a[0], a[3], a[1], a[4], a[5], a[6], a[7], a[12], a[8], a[9], a[10], a[11], a[13]]) + '\n')
# Table C
def chord(f):
    r = {}
    for l in open(f):
        a = l.rstrip('\n').split('\t')
        if a[0] == 'ROW': r[tuple(a[1:5])] = a[4:]
    return r
CA = chord(f'{R}/chord_stage2.log'); CB = chord(f'{R}/chord_branch.log')
seams = {}
for f, lab in [(f'{R}/seam_stage2.log', 's'), (f'{R}/seam_branch.log', 'b')]:
    for l in open(f):
        a = l.rstrip('\n').split('\t')
        if a[0] == 'SEAM': seams[(a[1], a[2], lab)] = a[3:]
with open(f'{R}/round3_seam.tsv', 'w') as o:
    o.write('''# round3_seam.tsv: review CC item 4. Squares and rectangles within 1e-6 degree of 45, centred and off centre (8, 5), and
# the hexagon at 30; the bottom section unturned, the top turned, height 25.
# Built by: an appended unit test in sections.rs (zz_seam_probe, not kept) for where start_right_of_centroid puts the seam
# and how many corners each count finds; crates/engine/tests/zz_r3_chord.rs (not kept) for the built mesh and the display.
# seam_top: where the top ring's start lands; gap: its distance from the nearest corner (mm); corners_drawn: corners() of
# the outline as drawn; corners_started_stage2: corners() of the started ring (what stage 2 counted); ring_corners_r3:
# the corners as drawn, found in the started ring by point (round 3, bottom and top).
# hand: corner-to-corner ruled solid by Simpson (exact for a ruled solid); mesh and shown are the built body.
#
# GO ON only if, after the repair, every row is joined corner to corner and its figure holds.
# RESULT: held. Stage 2 counted 5 corners wherever the seam fell 5.2e-8 or 5.2e-7 mm from a corner (squares at
# 45 +- 1e-7 and +- 1e-6, centred and off centre: 8 rows) and fell back on the old joining (mesh 22954.95 against 20303.30).
# Round 3 counts the corners as drawn: 4 (hexagon 6) in every row, every row is joined corner to corner, and the mesh is
# the hand figure to 1e-8 relative (worst 45.000001: 20303.300941 against 20303.300951, the twist sampled more finely)
# and inside the doubt.
#
outline\tdegrees\tseam_top\tgap_mm\tcorners_drawn\tcorners_started_stage2\tring_corners_r3\thand\tstage2_mesh\tstage2_shown\tstage2_doubt\tr3_mesh\tr3_shown\tr3_doubt\tr3_joined\tr3_mesh_holds\tr3_doubt_holds
''')
    for key in [k for k in CB if k[0] == 'C']:
        _, name, deg, _h = key
        s = seams[(name, deg, 's')]; b = seams[(name, deg, 'b')]
        sa = CA[key]; sb = CB[key]
        h = float(sb[1]); m = float(sb[2]); sh = float(sb[3]); er = float(sb[4])
        joined = 'corner to corner' if b[5] == b[6] == b[3] else 'OLD'
        o.write('\t'.join([name, deg, s[1], s[2], s[3], s[4], f'{b[5]}/{b[6]}', sb[1], sa[2], sa[3], sa[4], sb[2], sb[3], sb[4], joined,
                           str(abs(m - h) <= 1e-7 * h), str(abs(sh - h) <= er + 1e-8)]) + '\n')
with open(f'{R}/round3_chord.tsv', 'w') as o:
    o.write('''# round3_chord.tsv: review CC item 5. How far the side's triangles stand off the corner-to-corner ruled surface.
# Built by crates/engine/tests/zz_r3_chord.rs (not kept): sections.rs's loft on stage 2 (6ac97f5b, private copy) and on
# round 3; 40 x 39 points on every piece of every band of the ruled surface, each one's distance to the nearest side
# triangle (caps left out). most: over the whole side; ends: within 2/40 of a piece's ends; middle: within 2/40 of its
# middle. levels: heights of vertices (round 3 puts a vertex in the middle of a twisted cell, so its bands are levels/2).
# hand: the ruled solid by Simpson. The chord limit is 0.02 mm (sections.rs standoff()).
# Rule: stage 2 took the twist across the side's plane at one end of the piece; round 3 bounds every cell of the piece by
# ds dt |da x db| / (4 min_t |(1 - t) da + t db|) (side_twist), so its two triangles stand off at most a quarter of that,
# and a cell of four triangles round its middle stands off less again; bands and cuts each capped at 64.
#
# GO ON (repair) only if the limit holds within 64 bands; otherwise the changelog says where it stops.
# RESULT: held. Round 3's greatest distance is 0.004917 mm (at most 17 bands, under 64), every row under 0.02, and every
# mesh is the hand figure. Stage 2: 0.049378 at the steep twist of 44 degrees over 1 (ends 0.016428, middle 0.043724);
# eight of thirteen rows over 0.02. The sampling is of the surface at 1/40 of a piece; the nearest-triangle distance
# understates the error across a thin Loft's nearly flat side (its volume is the truer check, and holds).
#
outline\ttwist_deg\theight\thand\tstage2_mesh\tstage2_levels\tstage2_triangles\tstage2_most\tstage2_ends\tstage2_middle\tr3_mesh\tr3_levels\tr3_triangles\tr3_most\tr3_ends\tr3_middle\tr3_within_0.02\tr3_bands_within_64
''')
    for key in [k for k in CB if k[0] == 'D']:
        a = CA[key]; b = CB[key]
        o.write('\t'.join([key[1], key[2], key[3], b[1], a[2], a[5], a[6], a[7], a[8], a[9], b[2], b[5], b[6], b[7], b[8], b[9],
                           str(float(b[7]) <= 0.02), str(int(b[5]) <= 128)]) + '\n')
