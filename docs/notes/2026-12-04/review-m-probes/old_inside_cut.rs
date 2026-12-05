pub(crate) fn inside_cut(seated: bool, earlier: CutExtent, later: CutExtent) -> bool {
    let along = dot(earlier.drill, later.drill);
    if along.abs() < 1. - 1e-12 { return false; }
    let offset = sub(later.from, earlier.from);
    let t = dot(offset, earlier.drill);
    let across: P3 = std::array::from_fn(|i| offset[i] - t * earlier.drill[i]);
    if dot(across, across).sqrt() > SAME_CUT { return false; }
    let reach = |l: Option<f64>| l.unwrap_or(f64::INFINITY);
    if seated {
        return along > 0. && t.abs() <= SAME_CUT && reach(later.length) <= reach(earlier.length) + SAME_CUT;
    }
    // Where the later drill ends along the earlier's axis: its far end, or (drilled the other
    // way, back out of the earlier's cut) its beginning.
    let end = if along > 0. { t + reach(later.length) } else { t };
    end <= reach(earlier.length) + SAME_CUT
}
