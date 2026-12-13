//! Opt-in stage 1 measurements. A hidden window's first commit replays a manifest
//! on copies, on the same thread. No changes to the window's document or draft.
use super::*;
use makepad_widgets::makepad_draw::makepad_platform::makepad_hal::clock::thread_cpu_ns as cpu;
use solid_engine::solver_work::take;
use solid_model::SketchTie;
use std::cell::Cell;

#[derive(Default, Clone, Copy)]
struct Sample {
    other: usize,
    check: usize,
    nanos: u64,
    free: usize,
}

thread_local! {
    static ACTIVE: Cell<Option<Sample>> = const { Cell::new(None) };
}

pub(super) struct Check(u64);
pub(super) fn check() -> Option<Check> {
    let mut s = ACTIVE.get()?;
    s.other += take().calls;
    ACTIVE.set(Some(s));
    Some(Check(cpu()))
}

pub(super) fn free(n: usize) {
    if let Some(mut s) = ACTIVE.get() {
        s.free = n;
        ACTIVE.set(Some(s));
    }
}

impl Drop for Check {
    fn drop(&mut self) {
        let duration = cpu() - self.0;
        let mut s = ACTIVE.get().unwrap();
        s.nanos += duration;
        s.check += take().calls;
        ACTIVE.set(Some(s));
    }
}

// Upper estimate of the old points in the component, before solving.
// A point attachment is a graph seed. Give it a temporary side with
// just that one vertex in this copy. No such side enters a document.
fn reached(sk: &solid_model::Sketch, draft: &Drawing, pending_join: bool) -> usize {
    use solid_engine::Curve;
    if pending_join || !draft.part_snaps.is_empty() {
        return sk.points.len();
    }
    let mut g = sk.geometry();
    sk.hold_part(&mut g);
    let mut seeds = Vec::new();
    let points = draft
        .placements
        .iter()
        .filter_map(|(_, p)| p.point.map(SketchTie::Point));
    for tie in draft
        .ties
        .iter()
        .flat_map(|(_, v)| v.iter().copied())
        .chain(points)
    {
        match tie {
            SketchTie::Point(p) => {
                let Some(k) = g
                    .curves
                    .iter()
                    .map(|c| c.0)
                    .max()
                    .unwrap_or(0)
                    .checked_add(1)
                else {
                    return sk.points.len();
                };
                let seed = (k, Curve::Line { a: p, b: p });
                g.curves.push(seed);
                seeds.push(seed);
            }
            SketchTie::Curve(k) => {
                let Some(&seed) = g.curves.iter().find(|c| c.0 == k) else {
                    return sk.points.len();
                };
                seeds.push(seed);
            }
            SketchTie::Origin | SketchTie::Axis(_) => {}
            SketchTie::Edge(..) => return sk.points.len(),
        }
    }
    trade_component::points(&g, &seeds).len()
}

fn inputs(doc: &Document, id: ItemId, d: &Drawing, effect: Option<&Effect>) -> String {
    let Some(sk) = crate::features::sketch(doc, id) else {
        return "missing".into();
    };
    let draft = d.completed.as_deref().unwrap_or(d);
    let sides = match effect {
        Some(Effect::Path { segments, .. }) => segments.len(),
        Some(Effect::Add(Outline::Path { segments, .. })) => segments.len() + 1,
        Some(Effect::CheckJoin) | None => draft.segments.len() + 1,
        _ => 4,
    };
    let ties = draft.ties.iter().map(|(_, t)| t.len()).sum::<usize>()
        + draft.part_snaps.len()
        + draft
            .placements
            .iter()
            .filter(|(_, a)| a.point.is_some())
            .count()
        + usize::from(matches!(effect, Some(Effect::CheckJoin) | None));
    let arcs = sk
        .curves
        .iter()
        .filter(|(_, c)| matches!(c, solid_engine::Curve::Arc { .. }))
        .count();
    let old = if ties == 0 {
        0
    } else {
        reached(sk, draft, matches!(effect, Some(Effect::CheckJoin) | None))
    };
    format!(
        "{} {} {} {arcs} {sides} {ties} {old}",
        sk.curves.len(),
        sk.constraints.len(),
        sk.points.len()
    )
}

#[cfg(test)]
pub(crate) fn note(label: &str, doc: &Document, id: ItemId, d: &Drawing, effect: Option<&Effect>) {
    let thread = std::thread::current();
    eprintln!(
        "CWTEST {label} {} {}",
        thread.name().unwrap_or("-"),
        inputs(doc, id, d, effect)
    );
}

pub(crate) fn window(doc: &Document, id: ItemId, d: &Drawing, effect: &Effect) -> bool {
    #[cfg(test)]
    note("dispatch", doc, id, d, Some(effect));
    static GRID: std::sync::Once = std::sync::Once::new();
    GRID.call_once(|| {
        if let Some(path) = std::env::var_os("SOLID_CLOSE_GRID") {
            let path = std::path::PathBuf::from(path);
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                if let Err(e) = cell(path.parent().unwrap(), line) {
                    eprintln!("CWERROR {line} {e}");
                }
            }
            eprintln!("CWDONE");
        }
    });
    eprintln!("CWWINDOW {}", inputs(doc, id, d, Some(effect)));
    std::env::var_os("SOLID_CLOSE_SIMULATE").is_some()
}

// Each row gives the document stem, start x y, attachment (positive curve,
// negative point or zero for free) and number of corners on the typed chain.
fn cell(root: &std::path::Path, line: &str) -> Result<(), String> {
    let mut fields = line.split_whitespace();
    let stem = fields.next().unwrap();
    let mut doc = Document::open(&root.join(format!("{stem}.solid")))?;
    let xy = [
        fields.next().unwrap().parse().unwrap(),
        fields.next().unwrap().parse().unwrap(),
    ];
    let tie: i32 = fields.next().unwrap().parse().unwrap();
    let sides: usize = fields.next().unwrap().parse().unwrap();
    let ties = match tie.cmp(&0) {
        std::cmp::Ordering::Equal => vec![],
        std::cmp::Ordering::Less => vec![SketchTie::Point(tie.unsigned_abs())],
        std::cmp::Ordering::Greater => vec![SketchTie::Curve(tie as u32)],
    };
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    if d.place_tied(xy, 0.1, Placement::default(), ties) != Effect::Preview {
        return Err("start".into());
    }
    for text in std::iter::once("30 0")
        .chain(std::iter::repeat("4 90").take(sides - 4))
        .chain(["40 90", "30 180"])
    {
        if d.typed_with(text, false) != Effect::Preview {
            return Err(text.into());
        }
    }
    d.hover(*d.corners.last().unwrap());
    let effect = d.close();
    let info = inputs(&doc, 1, &d, Some(&effect));
    if std::env::var_os("SOLID_CLOSE_INPUTS_ONLY").is_some() {
        eprintln!("CWINPUT {stem} {info}");
        return Ok(());
    }
    ACTIVE.set(Some(Sample::default()));
    take();
    let start = cpu();
    let receipt = d.commit(&mut doc, 1, effect);
    let total = cpu() - start;
    let s = ACTIVE.take().unwrap();
    let other = s.other + take().calls;
    eprintln!(
        "CW {stem} {info} {} {other} {} {} {} {receipt}",
        s.free,
        s.check,
        total - s.nanos,
        s.nanos
    );
    Ok(())
}
