//! N-352, N-361 and N-364. The 216 hold cases and 57 tool cases each start with a fresh
//! document. All three Returns enter through the window's text input.
use super::*;
use crate::dimensions::Pick;
use solid_engine::{Constraint, Curve, Outline, SketchGeometry, P2};
use solid_model::{SketchPatternLayout, SketchRowDirection};
mod documents;
mod tools;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry {
    Width,
    Height,
    RectU,
    RectV,
    PointU,
    PointV,
    Corners,
    CircleU,
    CircleV,
    Diameter,
    RowX,
    RowY,
    SlotWidth,
    SlotLength,
    SlotShift,
}
use Entry::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Corner {
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}
use Corner::*;

impl Corner {
    // In point ID order. Crossing one axis also reverses the winding.
    fn points(self, [left, bottom, right, top]: [f64; 4]) -> [P2; 4] {
        let bl = [left, bottom];
        let br = [right, bottom];
        let tl = [left, top];
        let tr = [right, top];
        match self {
            BottomLeft => [bl, br, tr, tl],
            BottomRight => [br, bl, tl, tr],
            TopLeft => [tl, tr, br, bl],
            TopRight => [tr, tl, bl, br],
        }
    }

    fn check(self, g: &SketchGeometry, bounds: [f64; 4]) {
        for (i, wanted) in self.points(bounds).into_iter().enumerate() {
            let id = i as u32 + 1;
            let actual = point(g, id);
            assert!(
                (0..2).all(|axis| (actual[axis] - wanted[axis]).abs() < 0.0000005),
                "Point {id} at {actual:?}, expected {wanted:?}"
            );
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Free,
    Origin,
    Held,
    Converted,
    On,
    Horizontal,
    Vertical,
    Own,
    Opposite,
    Equal,
    Mirror,
    Full,
    Centre,
    Loose,
    LooseOrigin,
    Along,
    Span,
    Rim,
    Radius,
    Drawn,
    Point1 { corner: Corner, fixed: bool },
}
use Hold::*;

const HOLDS: [Hold; 12] = [Free, Origin, Held, Converted, On, Horizontal, Vertical, Own, Opposite, Equal, Mirror, Full];

#[derive(Debug, Clone, Copy)]
struct Case {
    field: Entry,
    hold: Hold,
    overlap: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Outcome {
    Reached,
    Moved,
    BecamePath,
    Refused,
}
use Outcome::*;

impl Case {
    fn new(field: Entry, hold: Hold) -> Self {
        Self { field, hold, overlap: false }
    }

    fn vertical(self) -> bool {
        matches!(self.field, Height | RectV | PointV | CircleV | RowY)
    }

    fn part(self) -> bool {
        matches!(self.hold, Converted | On | Along)
    }
    fn first(self) -> u32 {
        if self.part() {
            3
        } else if self.hold == Centre {
            2
        } else {
            1
        }
    }
    fn side(self) -> u32 {
        1 + u32::from(self.vertical() && !self.circle()) + u32::from(self.part())
    }
    fn circle(self) -> bool {
        matches!(self.field, CircleU | CircleV | Diameter)
    }
    fn row(self) -> bool {
        matches!(self.field, RowX | RowY)
    }
    fn slot(self) -> bool {
        matches!(self.field, SlotWidth | SlotLength | SlotShift)
    }

    fn start(self) -> P2 {
        match self.hold {
            Origin | Full | Converted | LooseOrigin | Drawn => [0., 0.],
            Centre => [-20., -10.],
            On | Along if self.vertical() != (self.hold == Along) => [20., 0.],
            On | Along => [0., 15.],
            _ => [10., 10.],
        }
    }
    fn height(self) -> f64 {
        if self.hold == Equal {
            40.
        } else {
            20.
        }
    }

    fn input(self) -> String {
        let [x, y] = self.start();
        let h = self.height();
        match self.field {
            Width => 60.,
            Height => h + 20.,
            RectU => x + if self.overlap { 60. } else { 30. },
            RectV => y + if self.overlap { 30. } else { h / 2. + 10. },
            PointU => x + 8.,
            PointV => y + 8.,
            CircleU => x + 10.,
            CircleV => y + 10.,
            Diameter => 30.,
            RowX => 85.,
            RowY => 75.,
            Corners => return format!("{},{y}; {},{y}; {},{}; {x},{}", x + 8., x + 40., x + 40., y + h, y + h),
            SlotWidth => return "0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8".into(),
            SlotLength => return "0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6".into(),
            SlotShift => return "10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6".into(),
        }
        .to_string()
    }

    fn expected(self) -> Outcome {
        match (self.field, self.hold) {
            (Width | Height, Point1 { fixed: true, .. }) => Moved,
            (RectU | RectV, Point1 { fixed: true, .. }) => Refused,
            (Width | Height, Origin | Held | Converted | On | LooseOrigin) | (Diameter, Rim) => Moved,
            (PointU | PointV, Loose | Vertical) | (PointU, Horizontal) => BecamePath,
            (Width | Height, Span)
            | (RectU | RectV, Origin | Held | Converted | On | Full | Mirror | Centre | LooseOrigin | Drawn)
            | (PointU | PointV, Origin | Held | Converted | On | Full)
            | (CircleU | CircleV, Origin | Held | Converted | On | Full | Rim)
            | (Diameter, Radius)
            | (SlotWidth | SlotShift, _) => Refused,
            (Corners, Free | Horizontal | Vertical) => Reached,
            (Corners, _) => Refused,
            _ => Reached,
        }
    }

    fn key(self) -> LiveId {
        match self.field {
            Width | Diameter => live_id!(param2),
            Height => live_id!(param3),
            RectV | CircleV | PointV => live_id!(param1),
            RowX => live_id!(copy_spacing),
            RowY => live_id!(copy_second_spacing),
            _ => live_id!(param0),
        }
    }

    fn type_value(self, app: &mut App, cx: &mut Cx) {
        let input = app.ui.text_input(cx, &[self.key()]);
        let text = self.input();
        app.type_into_field(&input, cx, &text);
        if self.row() {
            // The 24 recipe controls have their own Apply Row, outside Properties.
            let button = app.ui.button(cx, ids!(copy_apply));
            let actions = cx
                .capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
        } else {
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(input.widget_uid(), TextInputAction::Returned(text, Default::default()))
            });
            assert_eq!(app.commit_fields(cx, Some(&actions)), crate::commands::FieldCommit::Taken);
        }
    }
}

fn grid() -> Vec<Case> {
    let mut cells = vec![];
    for field in [Width, Height, RectU, RectV, PointU, PointV, Corners, CircleU, CircleV, Diameter, RowX, RowY] {
        for hold in HOLDS {
            let cell = Case::new(field, hold);
            if !cell.circle() || !matches!(hold, Horizontal | Vertical | Opposite) {
                cells.push(cell);
            }
        }
        if matches!(field, Width | Height | RectU | RectV) {
            for corner in [BottomLeft, BottomRight, TopLeft, TopRight] {
                for fixed in [false, true] {
                    cells.push(Case::new(field, Point1 { corner, fixed }));
                }
            }
        }
        let extra: &[Hold] = match field {
            Width | Height | RectU | RectV => &[Centre, Loose, LooseOrigin, Along, Span],
            PointU | PointV => &[Loose, Along],
            Corners => &[Along],
            CircleU | CircleV => &[Along, Rim],
            Diameter => &[Along, Rim, Radius],
            _ => &[],
        };
        cells.extend(extra.iter().map(|&hold| Case::new(field, hold)));
    }
    cells.extend([SlotWidth, SlotLength, SlotShift].map(|field| Case::new(field, Full)));
    cells
}

fn overlaps() -> Vec<Case> {
    [RectU, RectV]
        .into_iter()
        .flat_map(|field| {
            [Origin, Full, Own, Held, Converted, On, Drawn].map(|hold| Case { field, hold, overlap: true })
        })
        .collect()
}

fn point(g: &SketchGeometry, id: u32) -> P2 {
    dimensions::lookup(&g.points, id).unwrap()
}

fn close(actual: f64, wanted: f64) {
    assert!((actual - wanted).abs() < 0.0000005, "measured {actual}, expected {wanted}");
}
fn at(actual: P2, wanted: P2) {
    close(actual[0], wanted[0]);
    close(actual[1], wanted[1]);
}

impl Case {
    fn check_row(self, g: &SketchGeometry) {
        let [dx, dy] = if self.vertical() { [65., 75.] } else { [85., 55.] };
        let mut translations = vec![];
        for ((_, curve), offset) in g.curves.iter().rev().take(3).rev().zip([[dx, 0.], [0., dy], [dx, dy]]) {
            let (a, b) = curve.ends().unwrap();
            let start = self.first() + u32::from(self.vertical());
            for (source, copy) in [(start, a), (start + 1, b)] {
                let [x, y] = point(g, source);
                at(point(g, copy), [x + offset[0], y + offset[1]]);
                translations.extend([
                    Constraint::TranslationX(source, copy, offset[0]),
                    Constraint::TranslationY(source, copy, offset[1]),
                ]);
            }
        }
        assert_eq!(translations.len(), 12);
        for rel in translations {
            assert!(g.constraints.iter().any(|&(_, c)| c == rel), "{rel:?}");
        }
    }

    fn check_holds(self, before: &Document, after: &Document, id: ItemId) {
        let old = features::sketch(before, id).unwrap();
        let new = features::sketch(after, id).unwrap();
        let mut constraints = old.constraints.clone();
        for (_, c) in &mut constraints {
            match c {
                Constraint::Length(edge, v) if self.field == Width && *edge % 2 == 1 => *v = 60.,
                Constraint::Length(edge, v) if self.field == Height && *edge % 2 == 0 => *v = 40.,
                Constraint::Diameter(1, v) if self.field == Diameter => *v = 30.,
                _ => {}
            }
        }
        if self.row() {
            constraints.retain(|(_, c)| !matches!(c, Constraint::TranslationX(..) | Constraint::TranslationY(..)));
            assert_eq!(constraints, new.constraints[..constraints.len()]);
            assert_eq!(new.constraints.len(), constraints.len() + 12);
            self.check_row(&new.geometry());
            let SketchPatternLayout::Row { spacing, .. } = new.sketch_pattern(self.side()).unwrap().layout else {
                panic!()
            };
            assert_eq!(spacing, if self.vertical() { [65., 75.] } else { [85., 55.] });
        } else {
            assert_eq!(new.constraints, constraints, "{self:?} lost or changed a hold");
            let counters = |doc: &Document| {
                doc.to_json()
                    .split("\"next_ids\":")
                    .skip(1)
                    .map(|s| s.split(']').next().unwrap().to_owned())
                    .collect::<Vec<_>>()
            };
            assert_eq!(counters(after), counters(before));
            assert_eq!(new.points.len(), old.points.len());
            assert_eq!(new.curves.len(), old.curves.len());
            for (&(k, curve), &(j, other)) in old.curves.iter().zip(new.curves.iter()) {
                assert_eq!((k, curve.ends(), curve.center()), (j, other.ends(), other.center()));
            }
        }
        assert_eq!(new.outlines, old.outlines);
        assert_eq!(new.part_curves, old.part_curves);
        assert_eq!(after.item(id).unwrap().pick_names, before.item(id).unwrap().pick_names);
        for (&(k, p), &(j, q)) in old.points.iter().zip(new.points.iter()) {
            if self.row() && old.constraints.iter().any(|(_, c)| matches!(c,Constraint::TranslationX(_,b,_) if *b==k)) {
                continue;
            }
            assert_eq!((k, old.point_datum(k)), (j, new.point_datum(j)));
            if old.is_datum_point(k)
                || old.is_part_point(k)
                || old.constraints.iter().any(|&(_, c)| c == Constraint::Fix(k))
                || self.row()
            {
                assert_eq!(p, q);
            }
        }
    }

    fn reached(self, g: &SketchGeometry) {
        let [x, y] = self.start();
        let h = self.height();
        match self.field {
            PointU => close(point(g, self.first())[0], x + 8.),
            PointV => close(point(g, self.first())[1], y + 8.),
            Corners => {
                for (i, wanted) in [[x + 8., y], [x + 40., y], [x + 40., y + h], [x, y + h]].into_iter().enumerate() {
                    at(point(g, i as u32 + 1), wanted);
                }
            }
            SlotLength => {
                for (i, wanted) in
                    [[0., -6.], [60., -6.], [60., 6.], [0., 6.], [60., 0.], [0., 0.]].into_iter().enumerate()
                {
                    at(point(g, i as u32 + 1), wanted);
                }
            }
            SlotShift | SlotWidth => panic!(),
            CircleU | CircleV | Diameter => {
                let center = match self.field {
                    CircleU => [x + 10., y],
                    CircleV => [x, y + 10.],
                    Diameter if self.hold == Rim => [15., 10.],
                    _ => [x, y],
                };
                at(point(g, self.first()), center);
                let Curve::Circle { radius, .. } = g.curves[usize::from(self.part())].1 else { panic!() };
                close(radius * 2., if self.field == Diameter { 30. } else { 20. });
            }
            Width | Height | RectU | RectV => {
                if let Point1 { corner, fixed } = self.hold {
                    let bounds = match (self.field, fixed, corner) {
                        (Width, false, _) => [0., 10., 60., 30.],
                        (Height, false, _) => [10., 0., 50., 40.],
                        (RectU, false, _) => [20., 10., 60., 30.],
                        (RectV, false, _) => [10., 20., 50., 40.],
                        (Width, true, BottomLeft | TopLeft) => [10., 10., 70., 30.],
                        (Width, true, BottomRight | TopRight) => [-10., 10., 50., 30.],
                        (Height, true, BottomLeft | BottomRight) => [10., 10., 50., 50.],
                        (Height, true, TopLeft | TopRight) => [10., -10., 50., 30.],
                        _ => unreachable!(),
                    };
                    return corner.check(g, bounds);
                }
                let p: Vec<_> = (1..=4).map(|k| point(g, k - 1 + self.first())).collect();
                let square = self.hold == Equal && matches!(self.field, Width | Height);
                let w = if self.field == Width || square { 60. } else { 40. };
                let height = if self.field == Height || square { h + 20. } else { h };
                at(p[1], [p[0][0] + w, p[0][1]]);
                at(p[2], [p[0][0] + w, p[0][1] + height]);
                at(p[3], [p[0][0], p[0][1] + height]);
                if matches!(self.field, RectU | RectV) {
                    let delta = if self.overlap {
                        if self.vertical() {
                            20.
                        } else {
                            40.
                        }
                    } else {
                        10.
                    };
                    at(p[0], if self.vertical() { [x, y + delta] } else { [x + delta, y] });
                } else if self.hold == Full || self.expected() == Moved {
                    at(p[0], [x, y]);
                } else if !matches!(self.hold, Own | Opposite) {
                    at(p[0], [x + (40. - w) / 2., y + (h - height) / 2.]);
                }
            }
            RowX | RowY => {}
        }
    }

    fn before(self, g: &SketchGeometry) -> String {
        let [x, y] = self.start();
        let h = self.height();
        if self.slot() {
            for (i, wanted) in [[0., -6.], [40., -6.], [40., 6.], [0., 6.], [40., 0.], [0., 0.]].into_iter().enumerate()
            {
                at(point(g, i as u32 + 1), wanted);
            }
            return "0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6".into();
        }
        if let Point1 { corner, fixed } = self.hold {
            corner.check(g, [10., 10., 50., 30.]);
            let length = if self.vertical() { Constraint::Length(1, 40.) } else { Constraint::Length(2, 20.) };
            assert!(g.constraints.iter().any(|&(_, c)| c == length));
            assert_eq!(g.constraints.iter().any(|&(_, c)| c == Constraint::Fix(1)), fixed);
        } else if self.circle() {
            at(point(g, self.first()), [x, y]);
            let Curve::Circle { radius, .. } = g.curves[usize::from(self.part())].1 else { panic!() };
            close(radius, 10.);
        } else {
            for (i, wanted) in [[x, y], [x + 40., y], [x + 40., y + h], [x, y + h]].into_iter().enumerate() {
                at(point(g, self.first() + i as u32), wanted);
            }
        }
        match self.field {
            Width => 40.,
            Height => h,
            Diameter => 20.,
            RectU => x + 20.,
            RectV => y + h / 2.,
            PointU | CircleU => x,
            PointV | CircleV => y,
            RowX => 65.,
            RowY => 55.,
            Corners => return format!("{x},{y}; {},{y}; {},{}; {x},{}", x + 40., x + 40., y + h, y + h),
            _ => unreachable!(),
        }
        .to_string()
    }

    // N-358. A coordinate can move a corner away from an untied side,
    // just as a drag can. Check the actual panel shape on the reopened file.
    fn check_point_outline(self, doc: &Document, id: ItemId, bar: &str, first: bool) {
        let key = features::sketch(doc, id).unwrap().outlines[0].0;
        let outline = doc.sketch_outline(id, key).unwrap();
        if self.expected() == BecamePath {
            let [u, v] = if self.vertical() { [10., 18.] } else { [18., 10.] };
            let g = doc.sketch_geometry(id).unwrap();
            for (i, xy) in [[u, v], [50., 10.], [50., 30.], [10., 30.]].into_iter().enumerate() {
                at(point(&g, i as u32 + 1), xy);
            }
            assert!(matches!(outline, Outline::Path { .. }), "{outline:?}");
            assert_eq!(sketch_ui::outline_fields(&outline), vec![("Corners", format!("{u},{v}; 50,10; 50,30; 10,30"))]);
            let receipt = format!("Point 1 at ({u}, {v}). The outline is no longer a rectangle, so Width and Height are gone from Properties.");
            assert_eq!(bar.contains(&receipt), first, "{bar}");
        } else {
            assert!(matches!(outline, Outline::Rect { .. }), "{self:?} {outline:?}");
            assert!(!bar.contains("no longer a rectangle"), "{bar}");
        }
    }

    fn run(self) {
        let (mut cx, mut app, id) = self.open();
        let bytes = app.s.doc.to_json();
        let original = Document::from_json(&bytes).unwrap();
        let original_value = self.before(&original.sketch_geometry(id).unwrap());
        assert_eq!(app.ui.text_input(&cx, &[self.key()]).text(), original_value, "{self:?}");
        let mut saved = None;
        for attempt in 1..=3 {
            let revision = app.s.doc.revision();
            self.type_value(&mut app, &mut cx);
            let bar = app.ui.label(&cx, ids!(status)).text();
            let file = app.s.doc.to_json();
            let read = Document::from_json(&file).unwrap();
            let panel = app.ui.text_input(&cx, &[self.key()]).text();
            eprintln!("{self:?} {attempt} {} -> {panel} {bar}", self.input());
            self.check_holds(&original, &read, id);
            if self.expected() == Refused {
                assert_eq!(file, bytes, "{self:?} {bar}");
                assert_eq!(revision, app.s.doc.revision());
                assert_eq!(panel, original_value);
                let verb = if self.slot() || self.field == Corners { "stay at" } else { "stays" };
                assert!(bar.contains(&format!("{verb} {original_value}")) && !bar.contains("Updated outline"), "{bar}");
                let cause = match self.hold {
                    Origin | Drawn | LooseOrigin | Centre => "Origin",
                    Held | Converted => "Coincident",
                    On | Rim | Along => "Point on",
                    Full if self.slot() => "Diameter",
                    Full if self.circle() => "Diameter",
                    Full => "Length",
                    Mirror => "Symmetric",
                    Equal => "Equal",
                    Span => "Distance",
                    Radius => "Radius",
                    Own | Opposite => "Length",
                    Horizontal => "Horizontal",
                    Vertical => "Vertical",
                    Point1 { .. } => "Fix: Point 1",
                    Free | Loose => panic!(),
                };
                assert!(bar.contains(cause), "{bar}");
            } else {
                assert_eq!(panel, self.input(), "{self:?} {bar}");
                self.reached(&read.sketch_geometry(id).unwrap());
                if matches!(self.field, PointU | PointV) {
                    self.check_point_outline(&read, id, &bar, attempt == 1);
                }
                let repeated = attempt > 1 && app.s.shown_fields.iter().any(|(key, field, _)|
                    *key == self.key() && matches!(field, Field::Outline(..)));
                if self.expected() == Moved && !repeated {
                    let hold = match self.hold {
                        Origin | LooseOrigin => "Origin",
                        Held => "fixed",
                        Converted => "on the part",
                        On | Rim => "Point on",
                        Point1 { .. } => "Fix: Point 1",
                        _ => panic!(),
                    };
                    let [x, y] = self.start();
                    let [u, v] = match (self.field, self.hold) {
                        (Width, Point1 { corner: BottomRight | TopRight, .. }) => [20., 20.],
                        (Height, Point1 { corner: TopLeft | TopRight, .. }) => [30., 10.],
                        (Width, _) => [x + 30., y + 10.],
                        (Height, _) => [x + 20., y + 20.],
                        (Diameter, _) => [15., 10.],
                        _ => panic!(),
                    };
                    assert!(
                        bar.contains(hold)
                            && bar.contains(&format!("centre moved to ({u}, {v})"))
                            && bar.contains(&format!("{} mm", self.input())),
                        "{bar}"
                    );
                }
                let receipt = match self.field {
                    _ if repeated => "Outline unchanged",
                    _ if self.expected() == Moved => "centre moved",
                    RowX | RowY if attempt > 1 => "already has these settings",
                    RowX | RowY => "Updated the sketch row",
                    PointU | PointV => " at (",
                    Width | Height if matches!(self.hold, Own | Opposite | Full) => "Length",
                    Diameter if matches!(self.hold, Own | Full) => "Diameter",
                    _ => "Updated outline",
                };
                assert!(bar.contains(receipt), "{bar}");
                if attempt == 1 {
                    saved = Some(file);
                } else {
                    assert_eq!(saved.as_ref(), Some(&file));
                    assert_eq!(revision, app.s.doc.revision());
                }
            }
        }
        if self.expected() != Refused {
            assert!(app.s.doc.undo());
            assert_eq!(app.s.doc.sketch_geometry(id), original.sketch_geometry(id));
            if matches!(self.hold, Point1 { .. }) {
                assert_eq!(app.s.doc.to_json(), bytes, "{self:?} Undo");
            }
            if self.expected() == BecamePath {
                let key = features::sketch(&original, id).unwrap().outlines[0].0;
                assert_eq!(
                    app.s.doc.sketch_outline(id, key),
                    Some(Outline::Rect { center: [30., 20.], size: [40., 20.] })
                );
            }
        }
        assert!(!app.s.doc.can_undo());
    }
}

fn check(cases: Vec<Case>) {
    let mut failures = vec![];
    for cell in cases {
        if std::panic::catch_unwind(|| cell.run()).is_err() {
            failures.push(cell);
        }
    }
    assert!(failures.is_empty(), "{} failed: {failures:?}", failures.len());
}

#[test]
fn fourteen_overlaps_keep_the_ordered_points_curves_and_holds() {
    let cases = overlaps();
    assert_eq!(cases.len(), 14);
    check(cases);
}

#[test]
fn typed_values_by_hold() {
    let cells = grid();
    let all: Vec<_> = cells.iter().copied().chain(overlaps()).collect();
    assert_eq!(all.len(), 216);
    assert_eq!(
        [Reached, Moved, BecamePath, Refused].map(|outcome| all.iter().filter(|c| c.expected() == outcome).count()),
        [119, 19, 5, 73]
    );
    check(cells);
}

#[test]
fn by_hand_width_from_the_origin() {
    let cell = Case::new(Width, Origin);
    let (mut cx, mut app, id) = cell.open();
    let mut readings = vec![];
    for attempt in 0..3 {
        cell.type_value(&mut app, &mut cx);
        let bar = app.ui.label(&cx, ids!(status)).text();
        if attempt == 0 {
            assert!(bar.contains("centre moved to (30, 10)") && bar.contains("Origin"), "{bar}");
        } else {
            assert_eq!(bar, "Outline unchanged");
        }
        let read = Document::from_json(&app.s.doc.to_json()).unwrap();
        let g = read.sketch_geometry(id).unwrap();
        at(point(&g, 1), [0., 0.]);
        readings.push(point(&g, 2)[0]);
    }
    assert_eq!(readings, [60., 60., 60.]);
    assert!(app.s.doc.undo());
    assert!(!app.s.doc.can_undo());
}

#[test]
fn retyping_corners_preserves_slots_and_refuses_to_discard_a_held_edge() {
    let cell = Case::new(Corners, Own);
    let (mut cx, mut app, id) = cell.open();
    let old = app.s.doc.sketch_geometry(id).unwrap();
    let mut enter = |text: &str| {
        let field = app.ui.text_input(&cx, ids!(param0));
        app.type_into_field(&field, &mut cx, text);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(field.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
        });
        assert_eq!(app.commit_fields(&mut cx, Some(&actions)), crate::commands::FieldCommit::Taken);
        (app.s.doc.sketch_geometry(id).unwrap(), app.ui.label(&cx, ids!(status)).text())
    };
    let (translated, bar) = enter("50,10; 90,10; 90,30; 50,30");
    assert!(bar.contains("Updated outline"), "{bar}");
    assert_eq!(translated.constraints, old.constraints);
    assert_eq!(translated.curves, old.curves);
    at(point(&translated, 1), [50., 10.]);
    let (refused, bar) = enter("50,10; 70,10; 90,10; 90,30; 50,30");
    assert!(bar.contains("Corners stay at") && bar.contains("Length"), "{bar}");
    assert_eq!(refused, translated);
}

#[test]
fn a_miss_smaller_than_a_micron_still_matters_at_the_fields_precision() {
    let cell = Case::new(Width, Origin);
    let (mut cx, mut app, id) = cell.open();
    let before = app.s.doc.to_json();
    let field = app.ui.text_input(&cx, ids!(param0));
    app.type_into_field(&field, &mut cx, "20.000002");
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(), TextInputAction::KeyFocusLost));
    assert_eq!(app.commit_fields(&mut cx, Some(&actions)), crate::commands::FieldCommit::Taken);
    assert_eq!(before, app.s.doc.to_json(), "{id}");
    let bar = app.ui.label(&cx, ids!(status)).text();
    assert!(bar.contains("Centre u stays 20 mm") && bar.contains("Origin"), "{bar}");
}

#[test]
fn a_size_can_grow_left_from_a_fixed_right_corner_and_cannot_grow_through_two_fixes() {
    for both in [false, true] {
        let cell = Case::new(Width, Free);
        let (mut cx, mut app, id) = cell.open();
        app.s.doc.sketch_constrain(id, Constraint::Fix(3)).unwrap();
        if both {
            app.s.doc.sketch_constrain(id, Constraint::Fix(1)).unwrap();
        }
        app.document_changed(&mut cx);
        let before = app.s.doc.to_json();
        cell.type_value(&mut app, &mut cx);
        let bar = app.ui.label(&cx, ids!(status)).text();
        let read = Document::from_json(&app.s.doc.to_json()).unwrap();
        let g = read.sketch_geometry(id).unwrap();
        at(point(&g, 3), [50., 30.]);
        if both {
            assert_eq!(read.to_json(), before);
            assert!(bar.contains("Width stays 40 mm") && bar.contains("Fix"), "{bar}");
        } else {
            at(point(&g, 1), [-10., 10.]);
            assert!(bar.contains("centre moved to (20, 20)") && bar.contains("Fix: Point 3"), "{bar}");
        }
    }
}

/// N-366: the editor's gate (N-360) and `rectsize1` together, on the grid's documents whose
/// sketch follows the part's edges (Converted, On, Along). While those edges are checked, the
/// picked outline's or point's Width, Height, U, V, Diameter or Corners is not in Properties at
/// all (N-323, law 3: no figure of an unchecked pose; `sketch_panel`), so there is no such text
/// to type or to refuse, and the bar says the check. After the answer the field is back, and
/// the cell's value typed with the focus and Return, by the window and by the grid's own entry
/// (`commit_fields`), does what the control does, which waited for the answer before it picked:
/// the document, the bar and the field; and `commit_fields` answers Taken, a refusal of
/// `rectsize1`'s kind ("stays ...") included: the exit was applied and the input goes on.
#[test]
fn while_the_edges_are_checked_no_size_is_shown_and_after_the_answer_a_typed_size_is_mains() {
    let cells: Vec<Case> = grid().into_iter().filter(|c| c.part() && !c.row() && !c.slot()).collect();
    let mut faults = vec![];
    let mut kinds = vec![];
    for &cell in &cells {
        for window in [true, false] {
            let name = format!("{:?} {:?} by {}", cell.field, cell.hold, if window { "the window" } else { "commit_fields" });
            let (mut cx, mut app, id) = cell.checked();
            let mut wrong = vec![];
            if app.s.unchecked_editor() != Some(id) { wrong.push("the check does not run".to_string()); }
            if app.s.editor.as_ref().map(|e| e.picked.clone()) != Some(vec![cell.picked()]) { wrong.push("the pick is not held".into()); }
            if app.s.shown_fields.iter().any(|(k, ..)| *k == cell.key()) { wrong.push("its field is shown during the check".into()); }
            release_all(&mut app, &mut cx);
            let row = cell.after_answer(&mut app, &mut cx, window);
            let (mut cx, mut control, _) = cell.checked();
            release_all(&mut control, &mut cx);
            let theirs = cell.after_answer(&mut control, &mut cx, window);
            if row != theirs { wrong.push(format!("after the answer {:?} for the control's {:?}", row.1, theirs.1)); }
            if row.3 { wrong.push("commit_fields answered Refused after the answer".into()); }
            if !window { kinds.push(format!("{:?} {:?} {:?}: {}", cell.field, cell.hold, cell.expected(), row.1)); }
            if !wrong.is_empty() { faults.push(format!("{name}: {}", wrong.join(", "))); }
        }
    }
    eprintln!("sizes while the edges are checked: {} cells, {} faults\n{}", cells.len() * 2, faults.len(), kinds.join("\n"));
    assert!(!cells.is_empty() && faults.is_empty(), "{}", faults.join("\n"));
}

impl Case {
    /// The cell opened with the display worker and answered once (a pose solved against the
    /// part, so that Properties shows the sizes), then a circle added and Undo pressed with the
    /// answers held as the gate's table holds them (`edit_gate::tests::hold_nested`): the support
    /// edges' check runs, run by the Undo, as review BH ran it.
    fn checked(self) -> (Cx, App, ItemId) {
        let (mut cx, mut app, id) = self.open();
        assert!(self.part() && app.s.worker.is_some(), "{self:?}: answered by the display worker");
        app.s.doc.sketch_add(id, Outline::Circle { center: [-60., -60.], radius: 3. }).unwrap();
        app.document_changed(&mut cx);
        release_all(&mut app, &mut cx);
        app.s.gate_hold_all();
        app.s.gate_release(crate::answer_gate::Answer::Display);
        app.s.gate_release(crate::answer_gate::Answer::History);
        assert!(app.command(&mut cx, Command::Undo), "{self:?}: Undo");
        self.pick(&mut app, &mut cx);
        (cx, app, id)
    }

    fn picked(self) -> Pick {
        if matches!(self.field, PointU | PointV) { Pick::Point(self.first()) } else { Pick::Curve(self.side()) }
    }

    fn pick(self, app: &mut App, cx: &mut Cx) {
        app.s.select_sketch(Some(self.picked()), false);
        app.document_changed(cx);
    }

    fn shown(self, app: &App) {
        assert!(app.s.shown_fields.iter().any(|(k, ..)| *k == self.key()), "{self:?}: its field shown; said {:?}, picks {:?}, fields {:?}",
            app.status_text(), app.s.editor.as_ref().map(|e| e.picked.clone()), app.s.shown_fields.iter().map(|f| f.2.clone()).collect::<Vec<_>>());
    }

    /// The cell's value typed into its field with the focus, and Return: by the window
    /// (`handle_actions`) or by the grid's entry (`commit_fields`). Whether that answered Refused
    /// (by the window: false).
    fn enter(self, app: &mut App, cx: &mut Cx, window: bool) -> bool {
        draw(app, cx);
        let input = app.ui.text_input(cx, &[self.key()]);
        input.set_key_focus(cx);
        let text = self.input();
        app.type_into_field(&input, cx, &text);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(input.widget_uid(), TextInputAction::Returned(text, Default::default()))
        });
        if window {
            app.handle_actions(cx, &actions);
            return false;
        }
        let refused = app.commit_fields(cx, Some(&actions)) == crate::commands::FieldCommit::Refused;
        refused
    }

    /// After the answer: the cell's outline or point picked again (the answer drops the pick,
    /// law 4), its field shown, and the same entry. The document, the bar and the field, and what it answered.
    fn after_answer(self, app: &mut App, cx: &mut Cx, window: bool) -> (String, String, String, bool) {
        self.pick(app, cx);
        self.shown(app);
        let refused = self.enter(app, cx, window);
        (app.s.doc.to_json(), app.status_text(), app.ui.text_input(cx, &[self.key()]).text(), refused)
    }
}

fn release_all(app: &mut App, cx: &mut Cx) {
    for answer in crate::answer_gate::ANSWERS { app.s.gate_release(answer); }
    crate::refresh::tests::round(app, cx);
}

/// The window drawn (`edit_gate::tests::entries::draw`), so that a focus given names its widget.
fn draw(app: &mut App, cx: &mut Cx) {
    for window in cx.windows.id_iter().collect::<Vec<_>>() {
        let geom = &mut cx.windows[window].window_geom;
        geom.inner_size = dvec2(1400., 900.);
        geom.dpi_factor = 1.;
    }
    cx.redraw_all();
    let event = Event::Draw(std::mem::take(&mut cx.new_draw_event));
    app.handle_event(cx, &event);
}
