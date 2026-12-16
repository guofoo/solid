//! N-364. Draw through the editor, then replay the tuples reached with
//! dimensions in the release window. Expected points are in allocation order.
use super::*;
use crate::sketch_copies::CopyTool;
use crate::sketch_tools::{Effect, SketchTool};
use solid_engine::Plane;
mod poses;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Rectangle,
    Centred,
    AtOrigin,
    Point,
    Circle,
    Line,
    ClickClosed,
    Path,
    Arc,
    ClosingArc,
    Trim,
    Fillet,
    Slot,
    TypedSlot,
    RadiusSlot,
    WithoutParallel,
    FreeSlot,
}

#[derive(Debug)]
struct Trial {
    shape: Shape,
    copy: Option<CopyTool>,
    seed: bool,
    field: Entry,
    text: String,
    points: Vec<P2>,
    radii: Vec<f64>,
}

fn corners(l: f64, b: f64, r: f64, t: f64) -> Vec<P2> {
    vec![[l, b], [r, b], [r, t], [l, t]]
}
fn capsule(l: f64, r: f64, y: f64, radius: f64) -> Vec<P2> {
    let mut points = corners(l, y - radius, r, y + radius);
    points.extend([[r, y], [l, y]]);
    points
}
impl Trial {
    fn new(shape: Shape, field: Entry, text: impl ToString, points: Vec<P2>) -> Self {
        Self { shape, copy: None, seed: true, field, text: text.to_string(), points, radii: vec![] }
    }
    fn moved(&self) -> bool {
        self.shape == Shape::AtOrigin
    }
}

fn trials() -> Vec<Trial> {
    use self::Shape::*;
    let mut cells = vec![];
    for shape in [Rectangle, Centred] {
        for (field, text, [x, y, w, h]) in [
            (RectU, 40, [40., 20., 40., 20.]),
            (RectV, 30, [30., 30., 40., 20.]),
            (Width, 60, [30., 20., 60., 20.]),
            (Height, 40, [30., 20., 40., 40.]),
        ] {
            let mut points = corners(x - w / 2., y - h / 2., x + w / 2., y + h / 2.);
            if shape == Centred {
                points.insert(0, [x, y]);
            }
            cells.push(Trial::new(shape, field, text, points));
        }
    }
    for (field, text, w, h) in [(Width, 60, 60., 20.), (Height, 40, 40., 40.)] {
        let mut points = corners(0., 0., w, h);
        points.push([0., 0.]);
        cells.push(Trial::new(AtOrigin, field, text, points));
    }
    cells.push(Trial::new(Point, PointU, 40, vec![[40., 20.]]));
    cells.push(Trial::new(Point, PointV, 30, vec![[30., 30.]]));
    for copy in [None, Some(CopyTool::Offset), Some(CopyTool::Mirror), Some(CopyTool::Row), Some(CopyTool::Ring)] {
        for field in [CircleU, CircleV, Diameter] {
            let x = if field == CircleU { 40. } else { 30. };
            let y = if field == CircleV { 30. } else { 20. };
            let r = if field == Diameter { 15. } else { 10. };
            let mut points = vec![[x, y]];
            let mut radii = vec![r];
            match copy {
                None => (),
                Some(CopyTool::Offset) => radii.push(r + 5.),
                Some(CopyTool::Mirror) => {
                    points.extend([[0., 0.], [0., 50.], [0., 0.], [-x, y]]);
                    radii.push(r);
                }
                Some(CopyTool::Row) => {
                    points.push([x + 35., y]);
                    radii.push(r);
                }
                Some(CopyTool::Ring) => {
                    points.extend([[0., 0.], [-x, -y]]);
                    radii.push(r);
                }
            }
            let last = points.last().unwrap();
            let text = match field {
                CircleU => last[0],
                CircleV => last[1],
                _ => 2. * radii.last().unwrap(),
            };
            cells.push(Trial { copy, seed: copy.is_none(), radii, ..Trial::new(Circle, field, text, points) });
        }
    }
    for shape in [Slot, TypedSlot, RadiusSlot, WithoutParallel] {
        let mut points = capsule(0., 60., 0., 6.);
        points.push([0., 0.]);
        cells.push(Trial::new(shape, Corners, "0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6", points));
        if matches!(shape, Slot | WithoutParallel) {
            let mut points = capsule(0., 40., 0., 8.);
            points.push([0., 0.]);
            cells.push(Trial::new(shape, Corners, "0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8", points));
        }
    }
    cells.push(Trial::new(
        FreeSlot,
        Corners,
        "20,14; 60,14; 66,20 ~ 60,26; 20,26; 14,20 ~ 20,14",
        capsule(20., 60., 20., 6.),
    ));
    for shape in [Line, ClickClosed, Path] {
        cells.push(Trial::new(shape, Corners, "10,10; 70,10; 70,30; 10,30", corners(10., 10., 70., 30.)));
    }
    cells.push(Trial::new(
        Arc,
        Corners,
        "-2,10; 58,10; 68,20 ~ 58,30; -2,30",
        vec![[-2., 10.], [58., 10.], [58., 30.], [-2., 30.], [58., 20.]],
    ));
    cells.push(Trial::new(
        ClosingArc,
        Corners,
        "2,10; 62,10; 62,30; 2,30; -8,20 ~ 2,10",
        vec![[2., 10.], [62., 10.], [62., 30.], [2., 30.], [2., 20.]],
    ));
    cells.push(Trial::new(
        Trim,
        Corners,
        "12.92945,-24; 46.92945,-24; 46.92945,24; 12.92945,24; 12.92945,12.582105; -18.041065,0 ~ 12.92945,-12.582105",
        vec![
            [0., 0.],
            [0., 0.],
            [12.92945, -24.],
            [46.92945, -24.],
            [46.92945, 24.],
            [12.92945, 24.],
            [12.92945, -12.582105],
            [12.92945, 12.582105],
        ],
    ));
    for (l, r, text) in [
        (0., 54., "0,10; 54,10; 54,25; 52.535534,28.535534 ~ 49,30; 0,30"),
        (
            -4.285714,
            55.714286,
            "-4.285714,10; 55.714286,10; 55.714286,25; 54.24982,28.535534 ~ 50.714286,30; -4.285714,30",
        ),
    ] {
        // Point 3 is the sharp corner, outside the loop after Sketch Fillet.
        let mut points = corners(l, 10., r, 30.);
        points.extend([[r - 5., 25.], [r, 25.], [r - 5., 30.]]);
        cells.push(Trial::new(Fillet, Corners, text, points));
    }
    linked(&mut cells);
    cells
}

fn linked(cells: &mut Vec<Trial>) {
    use self::Shape::*;
    // The seed is 40 wide. An offset grows by 5 on each side. A row
    // translates by 45, a mirror reverses U and a half-turn reverses both.
    for (tool, shape, seed, l, r, text) in [
        (CopyTool::Offset, Rectangle, false, 0., 60., "-5,5; 65,5; 65,35; -5,35"),
        (CopyTool::Mirror, Rectangle, false, 0., 60., "0,10; -60,10; -60,30; 0,30"),
        (CopyTool::Mirror, Rectangle, false, 8., 52., "-8,10; -52,10; -52,30; -8,30"),
        (CopyTool::Row, Rectangle, false, 0., 60., "0,55; 60,55; 60,75; 0,75"),
        (CopyTool::Ring, Rectangle, false, 0., 60., "0,-10; -60,-10; -60,-30; 0,-30"),
        (CopyTool::Row, Line, true, 10., 54., "10,10; 54,10; 54,30; 10,30"),
        (CopyTool::Offset, FreeSlot, false, 0., 60., "0,9; 60,9; 71,20 ~ 60,31; 0,31; -11,20 ~ 0,9"),
        (CopyTool::Mirror, FreeSlot, false, 0., 60., "0,14; -60,14; -66,20 ~ -60,26; 0,26; 6,20 ~ 0,14"),
        (CopyTool::Mirror, FreeSlot, false, 8., 52., "-8,14; -52,14; -58,20 ~ -52,26; -8,26; -2,20 ~ -8,14"),
        (CopyTool::Row, FreeSlot, false, 0., 60., "0,59; 60,59; 66,65 ~ 60,71; 0,71; -6,65 ~ 0,59"),
        (CopyTool::Ring, FreeSlot, false, 0., 60., "0,-14; -60,-14; -66,-20 ~ -60,-26; 0,-26; 6,-20 ~ 0,-14"),
    ]
    .into_iter()
    .chain(
        [CopyTool::Offset, CopyTool::Mirror, CopyTool::Row, CopyTool::Ring]
            .map(|tool| (tool, FreeSlot, true, 8., 52., "8,14; 52,14; 58,20 ~ 52,26; 8,26; 2,20 ~ 8,14")),
    ) {
        let slot = shape == FreeSlot;
        let mut points = if slot { capsule(l, r, 20., 6.) } else { corners(l, 10., r, 30.) };
        let original = points.clone();
        match tool {
            CopyTool::Offset if slot => points.extend(corners(l, 9., r, 31.)), // cap centres shared
            CopyTool::Offset => points.extend(corners(l - 5., 5., r + 5., 35.)),
            CopyTool::Row => points.extend(original.iter().map(|&[x, y]| [x, y + 45.])),
            CopyTool::Mirror => {
                points.extend([[0., 0.], [0., 60.], [0., 0.]]);
                points.extend(original.iter().map(|&[x, y]| [-x, y]));
            }
            CopyTool::Ring => {
                points.push([0., 0.]);
                points.extend(original.iter().map(|&[x, y]| [-x, -y]));
            }
        }
        cells.push(Trial { copy: Some(tool), seed, ..Trial::new(shape, Corners, text, points) });
    }
}

// Plane clicks go through the same gesture and command completions as the
// viewport. Picks are made at the drawn geometry, never by assigning IDs.
struct Window {
    cx: Cx,
    app: App,
    id: ItemId,
}

impl Window {
    fn new() -> Self {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.sketch_command(&mut cx, SketchCommand::New(Plane::Xz));
        let id = app.s.editor.as_ref().unwrap().id;
        Self { cx, app, id }
    }
    fn command(&mut self, command: SketchCommand) {
        self.app.sketch_command(&mut self.cx, command);
    }
    fn click(&mut self, p: P2) {
        let effect = self.app.s.editor.as_mut().unwrap().drawing.click(p, 0.1);
        self.app.drawing_effect(&mut self.cx, effect);
    }
    fn draw(&mut self, tool: SketchTool, ps: &[P2]) {
        self.command(SketchCommand::Tool(tool));
        for &p in ps {
            self.click(p);
        }
    }
    fn pick(&mut self, ps: &[P2]) {
        self.command(SketchCommand::Tool(SketchTool::Pick));
        for (i, &p) in ps.iter().enumerate() {
            self.app.s.pick_sketch_at(p, 0.1, i > 0);
        }
        self.app.document_changed(&mut self.cx);
    }
    fn size(&mut self, value: &str) {
        self.app.ui.text_input(&self.cx, ids!(sketch_size)).set_text(&mut self.cx, value);
    }
    fn prepare(&mut self, shape: Shape, copy: Option<CopyTool>, seed: bool) {
        use self::Shape::*;
        let mut side = [30., 10.];
        let square = corners(10., 10., 50., 30.);
        match shape {
            Rectangle | Fillet => {
                self.draw(SketchTool::Rectangle, &[square[0], square[2]]);
                if shape == Fillet {
                    self.pick(&[square[2]]);
                    self.size("5");
                    self.command(SketchCommand::Fillet);
                }
            }
            Centred => self.draw(SketchTool::CentreRectangle, &[[30., 20.], square[2]]),
            AtOrigin => {
                self.draw(SketchTool::Rectangle, &[[0., 0.], [40., 20.]]);
                side = [20., 0.];
            }
            Point => {
                side = [30., 20.];
                self.draw(SketchTool::Point, &[side]);
            }
            Circle => {
                side = [40., 20.];
                self.draw(SketchTool::Circle, &[[30., 20.], side]);
            }
            Line | ClickClosed | ClosingArc | Path => {
                self.draw(if shape == Path { SketchTool::Path } else { SketchTool::Line }, &square);
                if shape == Line {
                    let effect = self.app.s.editor.as_mut().unwrap().drawing.close();
                    self.app.drawing_effect(&mut self.cx, effect);
                } else {
                    if shape == ClosingArc {
                        self.command(SketchCommand::Arc);
                    }
                    self.click(square[0]);
                }
            }
            Arc => {
                self.draw(SketchTool::Path, &square[..2]);
                self.command(SketchCommand::Arc);
                for p in [square[2], [60., 20.], square[3], square[0]] {
                    self.click(p);
                }
            }
            Trim => {
                self.draw(SketchTool::Circle, &[[0., 0.], [20., 0.]]);
                self.draw(SketchTool::Rectangle, &[[16., -24.], [40., 24.]]);
                self.draw(SketchTool::Trim, &[[20., 0.], [16., 0.]]);
                side = [28., -24.];
            }
            FreeSlot => {
                self.draw(SketchTool::Slot, &[[10., 20.], [50., 20.], [50., 26.]]);
                side = [30., 14.];
            }
            Slot | TypedSlot | RadiusSlot | WithoutParallel => {
                self.draw(SketchTool::Slot, &[[0., 0.], [40., 0.]]);
                if shape == TypedSlot {
                    self.app.size_returned(&mut self.cx, "12", false);
                } else {
                    self.click([40., 6.]);
                }
                side = [20., 6.];
                if shape == RadiusSlot {
                    self.pick(&[[46., 0.]]);
                    self.command(SketchCommand::Constrain(dimensions::Command::Dimension));
                }
                if shape == WithoutParallel {
                    let s = features::sketch(&self.app.s.doc, self.id).unwrap();
                    let &(key, _) = s.constraints.iter().find(|(_, c)| matches!(c, Constraint::Parallel(..))).unwrap();
                    self.app.s.select_sketch(Some(Pick::Label(key)), false);
                    self.app.drawing_effect(&mut self.cx, Effect::Delete);
                }
            }
        }
        if let Some(tool) = copy {
            let mut picks = match shape {
                Circle => vec![side],
                FreeSlot => vec![side, [56., 20.], [30., 26.], [4., 20.]],
                _ => vec![side, [50., 20.], [30., 30.], [10., 20.]],
            };
            let circle = shape == Circle;
            let (size, target) = match tool {
                CopyTool::Mirror => {
                    self.draw(SketchTool::Centreline, &[[0., 0.], [0., if circle { 50. } else { 60. }]]);
                    picks.push([0., 35.]);
                    ("", [-side[0], side[1]])
                }
                CopyTool::Offset => ("5", if circle { [45., 20.] } else { [side[0], side[1] - 5.] }),
                CopyTool::Row if circle => ("2, 35, X", [75., 20.]),
                CopyTool::Row => ("2, 45, Y", [side[0], side[1] + 45.]),
                CopyTool::Ring => {
                    picks.push([0., 0.]);
                    ("2", [-side[0], -side[1]])
                }
            };
            self.pick(&picks);
            self.size(size);
            self.command(SketchCommand::Copy(tool));
            assert_eq!(features::sketch(&self.app.s.doc, self.id).unwrap().outlines.len(), 2, "{}", self.status());
            if !seed {
                side = target;
            }
        }
        self.pick(&[side]);
    }
    fn status(&self) -> String {
        self.app.ui.label(&self.cx, ids!(status)).text()
    }
    fn enter(&mut self, key: LiveId, text: &str) {
        let input = self.app.ui.text_input(&self.cx, &[key]);
        self.app.type_into_field(&input, &mut self.cx, text);
        let actions = self.cx.capture_actions(|cx| {
            cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
        });
        assert_eq!(self.app.commit_fields(&mut self.cx, Some(&actions)), crate::commands::FieldCommit::Taken);
    }
}

// Constraint totals in the tool-drawn files, before the first Return.
fn hold_count(shape: Shape, copy: Option<CopyTool>) -> usize {
    use self::Shape::*;
    match copy {
        Some(tool) => {
            let counts = match tool {
                CopyTool::Mirror => [5, 11, 16],
                CopyTool::Offset => [1, 12, 17],
                CopyTool::Row => [3, 12, 19],
                CopyTool::Ring => [3, 9, 14],
            };
            counts[match shape {
                Circle => 0,
                Rectangle | Line => 1,
                FreeSlot => 2,
                _ => unreachable!(),
            }]
        }
        None => match shape {
            Point | Circle => 0,
            Rectangle | Line | ClickClosed | Path => 4,
            Centred | Arc | ClosingArc => 5,
            AtOrigin => 6,
            FreeSlot => 7,
            WithoutParallel | Trim => 8,
            Slot | Fillet => 9,
            TypedSlot | RadiusSlot => 10,
        },
    }
}

impl Trial {
    fn run(&self) {
        let mut w = Window::new();
        w.prepare(self.shape, self.copy, self.seed);
        let case = Case::new(self.field, Free);
        let key = case.key();
        let before = w.app.s.doc.to_json();
        let original = Document::from_json(&before).unwrap();
        let old = features::sketch(&original, w.id).unwrap();
        assert_eq!(old.constraints.len(), hold_count(self.shape, self.copy), "{self:?}");
        let mut first = None;
        for n in 1..=3 {
            let rev = w.app.s.doc.revision();
            w.enter(key, &self.text);
            let bar = w.status();
            let file = w.app.s.doc.to_json();
            let doc = Document::from_json(&file).unwrap();
            let panel = w.app.ui.text_input(&w.cx, &[key]).text();
            eprintln!(
                "tool {:?} {:?} seed={} {:?} {n} {} -> {panel} {bar}",
                self.shape, self.copy, self.seed, self.field, self.text
            );
            case.check_holds(&original, &doc, w.id);
            assert_eq!(panel, self.text, "{bar}");
            let s = features::sketch(&doc, w.id).unwrap();
            for &(edge, _) in &old.curves {
                assert_eq!(s.sketch_pattern(edge), old.sketch_pattern(edge));
            }
            if self.field == Corners {
                let outline = s.outlines[usize::from(!self.seed)].0;
                assert_eq!(
                    sketch_ui::outline_fields(&doc.sketch_outline(w.id, outline).unwrap()),
                    vec![("Corners", self.text.clone())]
                );
            }
            assert_eq!(s.points.len(), self.points.len());
            for (i, &xy) in self.points.iter().enumerate() {
                assert_eq!(s.points[i].0, i as u32 + 1);
                at(s.points[i].1, xy);
            }
            let radii: Vec<_> = s
                .curves
                .iter()
                .filter_map(|(_, c)| if let Curve::Circle { radius, .. } = c { Some(*radius) } else { None })
                .collect();
            assert_eq!(radii.len(), self.radii.len());
            for (r, wanted) in radii.into_iter().zip(&self.radii) {
                close(r, *wanted);
            }
            if n > 1 && self.shape != Shape::Point {
                assert_eq!(bar, "Outline unchanged");
            } else if self.moved() {
                let center = if self.field == Width { "(30, 10)" } else { "(20, 20)" };
                assert!(bar.contains(&format!("centre moved to {center}")) && bar.contains("Origin"), "{bar}");
            } else if self.shape == Shape::Point {
                assert!(bar.contains("Point 1 at"), "{bar}");
            } else {
                assert!(bar.contains("Updated outline"), "{bar}");
            }
            if let Some(saved) = &first {
                assert_eq!(&file, saved);
                assert_eq!(w.app.s.doc.revision(), rev);
            } else {
                assert_ne!(file, before);
                first = Some(file);
            }
        }
        assert!(w.app.s.doc.undo());
        assert_eq!(w.app.s.doc.to_json(), before);
    }
}

#[test]
fn dimension_backed_tool_edits() {
    let cells = trials();
    assert_eq!(cells.len(), 57);
    assert_eq!(cells.iter().filter(|c| c.moved()).count(), 2);
    let mut failures = vec![];
    for cell in cells {
        if std::panic::catch_unwind(|| cell.run()).is_err() {
            failures.push((cell.shape, cell.copy, cell.seed, cell.text));
        }
    }
    assert!(failures.is_empty(), "{} failed: {failures:?}", failures.len());
}

#[test]
fn slot_holds_still_refuse_a_shift_a_broken_tangency_and_a_driven_width() {
    use self::Shape::*;
    let mut count = 0;
    for shape in [Slot, WithoutParallel, TypedSlot, RadiusSlot] {
        let mut w = Window::new();
        w.prepare(shape, None, true);
        let before = w.app.s.doc.to_json();
        let rev = w.app.s.doc.revision();
        let old = "0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6";
        let mut requests = vec![
            ("10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6", "Origin"),
            ("0,-6; 40,-6; 48,0 ~ 40,6; 0,6; -6,0 ~ 0,-6", "Tangent"),
        ];
        if matches!(shape, TypedSlot | RadiusSlot) {
            requests.push((
                "0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8",
                if shape == TypedSlot { "Diameter" } else { "Radius" },
            ));
        }
        for (text, reason) in requests {
            count += 1;
            for _ in 1..=3 {
                w.enter(live_id!(param0), text);
                let bar = w.status();
                assert!(bar.contains(&format!("Corners stay at {old}")) && bar.contains(reason), "{bar}");
                assert_eq!(w.app.ui.text_input(&w.cx, ids!(param0)).text(), old);
                assert_eq!(w.app.s.doc.revision(), rev);
                assert_eq!(w.app.s.doc.to_json(), before);
            }
        }
    }
    assert_eq!(count, 10);
}
