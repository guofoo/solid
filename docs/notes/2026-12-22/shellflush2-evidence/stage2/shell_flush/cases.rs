#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Single,
    Wedge,
    Loft,
    Step,
    Half,
    Strip,
    Bare,
    Closed,
    Top,
    Both,
    Minimum,
    Rib,
    Pocket,
    Draft,
    DraftCut,
    TwoSlopes,
    Chamfer,
    Cylinder,
    MirrorX,
    MirrorY,
    Reverse,
}

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub shape: Shape,
    pub slope: f64,
    pub wall: f64,
    pub inset: f64,
    pub length: f64,
    pub width: f64,
    pub height: f64,
}

impl Case {
    pub fn right(self) -> f64 {
        if self.shape == Shape::Chamfer {
            70.
        } else {
            80. - 40. * self.slope
        }
    }

    pub fn open_bottom(self) -> bool {
        !matches!(self.shape, Shape::Closed | Shape::Top)
    }

    pub fn open_top(self) -> bool {
        matches!(self.shape, Shape::Top | Shape::Both)
    }

    pub fn half(self) -> bool {
        matches!(self.shape, Shape::Half | Shape::Minimum)
    }
}

const BOSS: Case = Case {
    shape: Shape::Single,
    slope: 0.25,
    wall: 0.05,
    inset: 0.,
    length: 20.,
    width: 8.,
    height: 12.,
};

pub fn reduction() -> Vec<Case> {
    use Shape::*;
    let mut rows = Vec::new();
    for shape in [Loft, Wedge, Single] {
        for wall in [0.05, 3.95] {
            rows.push(Case {
                shape,
                slope: if shape == Loft { 0.2 } else { 0.25 },
                wall,
                ..BOSS
            });
        }
    }
    for shape in [Step, Half, Strip, Minimum, Bare, Closed, Top, Both] {
        let mut case = Case { shape, ..BOSS };
        if matches!(shape, Strip | Minimum) {
            case.length = case.right() + 80.;
        }
        if shape == Step {
            case.width = 140.;
        }
        if case.half() {
            case.width = 70.;
        }
        rows.push(case);
    }
    for shift in [0.001, 0.01, 0.1, 1.] {
        for inset in [shift, -shift] {
            rows.push(Case { inset, ..BOSS });
        }
    }
    for slope in [0., 0.01, 0.05, 0.1, 0.2, 0.5, 0.75, 1.] {
        rows.push(Case { slope, ..BOSS });
    }
    for wall in [0.01, 0.1, 0.5, 1., 2., 3., 3.99, 3.999] {
        rows.push(Case { wall, ..BOSS });
    }
    for length in [0.5, 2., 8., 40.] {
        rows.push(Case { length, ..BOSS });
    }
    for width in [0.5, 2., 20., 100.] {
        rows.push(Case { width, ..BOSS });
    }
    for height in [0.1, 1., 4., 30.] {
        rows.push(Case { height, ..BOSS });
    }
    rows
}

pub fn related() -> Vec<Case> {
    use Shape::*;
    let mut rows = Vec::new();
    for shape in [
        Rib, Pocket, Draft, DraftCut, TwoSlopes, Chamfer, Cylinder, MirrorX, MirrorY, Reverse,
    ] {
        for wall in [0.05, 1.] {
            rows.push(Case {
                shape,
                wall,
                slope: if shape == Chamfer { 1. } else { 0.25 },
                ..BOSS
            });
        }
    }
    rows
}
