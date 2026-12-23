//! One row per stock, layout and wall. Lengths in mm, centred on XY.
//! An open top always belongs to the first step. The bottom always opens.
use StepKind::*;
use Stock::*;

#[derive(Copy, Clone, PartialEq)]
pub enum Stock {
    Draft(f64), // side slope, positive inward
    Loft,
    StraightLoft,
    Wedge,
    Small(f64),
    Block,
    Bevel,
    Pyramid,
}

impl Stock {
    pub fn slopes(self) -> [f64; 2] {
        match self {
            Draft(k) | Small(k) => [k, k],
            Loft => [0.2, 0.175],
            Wedge => [0.25, 0.],
            _ => [0., 0.],
        }
    }

    pub fn base(self) -> [f64; 2] {
        match self {
            Draft(_) | Loft | StraightLoft | Wedge => [160., 140.],
            Pyramid => [60., 60.],
            _ => [80., 60.],
        }
    }
}

#[derive(Copy, Clone, PartialEq)]
pub enum StepKind {
    Rib,
    Boss,
    Pocket,
    Island,
    TopBevel,
}

// Centre, width and depth, height (positive even for a pocket).
#[derive(Copy, Clone)]
pub struct Step(pub StepKind, pub [f64; 2], pub [f64; 2], pub f64);

#[derive(Clone)]
pub struct Case {
    pub name: String,
    pub stock: Stock,
    pub steps: Vec<Step>,
    pub open: bool,
    pub wall: f64,
    pub layout: &'static str,
    pub first_event: f64,
}

pub fn generated(stocks: Vec<(String, Stock)>) -> Vec<Case> {
    let mut cases = vec![];
    for (label, stock) in stocks {
        let rib = Step(Rib, [0., 0.], [16., 8.], 12.);
        let mut layouts = vec![
            ("one", vec![rib], vec![4.]),
            (
                "touch",
                vec![
                    Step(Boss, [-6., 0.], [12., 8.], 12.),
                    Step(Boss, [6., 0.], [12., 8.], 12.),
                ],
                vec![4.],
            ),
            (
                "equal_open",
                vec![rib, Step(Boss, [12., 20.], [12., 8.], 12.)],
                vec![4.],
            ),
            (
                "neck",
                vec![
                    rib,
                    Step(Pocket, [-30., -8.], [12., 12.], 10.),
                    Step(Pocket, [-30., 8.], [12., 12.], 10.),
                ],
                vec![2., 4.],
            ),
            (
                "four",
                vec![
                    rib,
                    Step(Boss, [10., -22.], [4., 8.], 8.),
                    Step(Boss, [26., 22.], [12., 6.], 14.),
                    Step(Pocket, [-30., 10.], [14., 14.], 9.),
                ],
                vec![2., 3., 4.],
            ),
            (
                "island",
                vec![
                    Step(Pocket, [0., 0.], [80., 54.], 16.),
                    Step(Island, [0., 0.], [16., 8.], 9.),
                ],
                vec![4.],
            ),
        ];
        let k = stock.slopes()[0];
        if k > 0. {
            layouts.push((
                "flush",
                vec![Step(Boss, [70. - 40. * k, 0.], [20., 8.], 12.)],
                vec![4.],
            ));
        }
        for (layout, steps, events) in layouts {
            let mut walls = vec![0.05];
            for &t in &events {
                walls.extend([t - 0.05, t, t + 0.05]);
            }
            for wall in walls {
                cases.push(Case {
                    name: format!("{label}_{layout}_{wall}"),
                    stock,
                    steps: steps.clone(),
                    open: layout == "equal_open",
                    wall,
                    layout,
                    first_event: events[0],
                });
            }
        }
    }
    cases
}

// Review DK, F1–F8. In F1 the projections overlap, in F2 just one roof
// moves. F3–F6 lose a face, F7 nearly loses one, F8 has four-plane corners.
pub fn reviewed() -> Vec<Case> {
    let mut cases = vec![];
    let small = Small(0.03);
    let rib = Step(Rib, [0., 0.], [20., 12.], 12.);
    let threshold = 1. / (2. - 2_f64.sqrt()) - 1e-8;
    let mut add = |layout: &'static str, stock, steps: Vec<Step>, walls: &[f64]| {
        for &wall in walls {
            cases.push(Case {
                name: format!("{layout}_{wall}"),
                stock,
                steps: steps.clone(),
                open: layout == "f2",
                wall,
                layout,
                first_event: if matches!(layout, "f1" | "f2") {
                    f64::INFINITY
                } else {
                    0.
                },
            });
        }
    };
    add(
        "f1",
        small,
        vec![rib, Step(Boss, [14., -18.], [12., 12.], 12.)],
        &[1., 1.5, 2.],
    );
    add(
        "f2",
        small,
        vec![
            Step(Boss, [-15., 0.], [16., 16.], 12.),
            Step(Boss, [15., 0.], [16., 16.], 12.),
        ],
        &[0.5, 1., 2.],
    );
    add(
        "f3",
        small,
        vec![rib, Step(Boss, [-28., -18.], [4., 8.], 8.)],
        &[2., 2.5, 3.],
    );
    add("f4_in", small, vec![rib], &[6.]);
    add("f4_out", Small(-0.03), vec![rib], &[6., 6.5, 8.]);
    add(
        "f5",
        small,
        vec![
            Step(Pocket, [-22., -8.], [12., 12.], 12.),
            Step(Pocket, [-22., 8.], [12., 12.], 12.),
            Step(Boss, [14., 0.], [20., 12.], 12.),
        ],
        &[2., 2.5, 3.],
    );
    add(
        "f6",
        Block,
        vec![Step(TopBevel, [0., 0.], [24., 16.], 12.)],
        &[2., 3.],
    );
    add("f7_rib", Bevel, vec![rib], &[threshold]);
    add(
        "f7_pocket",
        Bevel,
        vec![Step(Pocket, [0., 0.], [24., 16.], 12.)],
        &[threshold],
    );
    add(
        "f8_flush",
        small,
        vec![Step(Boss, [28.8, 0.], [20., 20.], 12.)],
        &[1.],
    );
    add("f8_pyramid", Pyramid, vec![], &[1.]);
    cases
}
