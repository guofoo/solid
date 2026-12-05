"""Takes one repair of review W's round out of the worktree, for N-103's check.
1: the fallback back to "widened round the new figure"; 2: closure off; 3: the sign rule back;
4: the convergence checks off; 5: the origin as the frame."""
import sys
root = '/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewW/replay/source/crates/engine/src/'
which = int(sys.argv[1])


def edit(path, pairs):
    p = root + path
    s = open(p).read()
    for a, b in pairs:
        assert a in s, (path, a[:80])
        s = s.replace(a, b)
    open(p, 'w').write(s)


if which == 1:
    edit('digits.rs', [(
        '''    if !((ours.value - kernel.value).abs() + ours.error <= kernel.error) {
        return Err("outside the kernel's interval");
    }
    if !(shown_step(ours.error) < shown_step(kernel.error)) {
        return Err("no more digits than the kernel's");
    }
    Ok(ours)''',
        '''    let d = (ours.value - kernel.value).abs();
    Ok(Bounded { value: ours.value, error: if d > ours.error + kernel.error { d } else { ours.error } })''')])
elif which == 2:
    edit('exact/measure.rs', [
        ('''    out.volume_error = error(VOLUME, 1.).max(highest - lowest);''',
         '''    out.volume_error = error(VOLUME, 1.); let _ = (highest, lowest);'''),
        ('''    if !(volume > 0. && area > 0. && volume.is_finite() && area.is_finite()) {
        out.refused''', '''    out.refused = None;
    if !(volume > 0. && area > 0. && volume.is_finite() && area.is_finite()) {
        out.refused'''),
    ])
    edit('digits.rs', [(
        '''        if let Some(i) = (0..3).find(|&i| !(m.centre[i] >= lo[i] - room && m.centre[i] <= hi[i] + room)) {''',
        '''        if let Some(i) = (0..3).find(|&i| false && !(m.centre[i] >= lo[i] - room && m.centre[i] <= hi[i] + room)) {''')])
elif which == 3:
    edit('exact/measure.rs', [(
        '''            Some(_) => high.scaled(turns[f]),''',
        '''            Some(_) => high.scaled(if high.0[AREA] < 0. { -1. } else { 1. }),''')])
elif which == 4:
    edit('exact/measure.rs', [
        ('const SETTLED: f64 = 1e-12;', 'const SETTLED: f64 = 1e300;'),
        ('const MOVED: f64 = 5e-5;', 'const MOVED: f64 = 1e300;'),
    ])
elif which == 5:
    edit('exact/measure.rs', [
        ('''    let origin = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.);''', '''    let origin = [0.; 3];'''),
        ('''                face.base = if apex >= low - reach && apex <= high + reach { apex } else { h };''', '''                face.base = if c.m != 0. { apex } else { h };'''),
        ('''    let point = 1e-15 * body.far;''', '''    let point = 0. * body.far;'''),
    ])
