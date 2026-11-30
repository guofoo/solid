//! The shapes an item can be, and their parameters.

use solid_engine::Solid;
use std::f64::consts::PI;

/// Which primitive a [`Shape`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    /// A rectangular block.
    Box,
    /// A round bar, the same radius all the way up.
    Cylinder,
    /// A round bar that narrows (or widens) to another radius at the top; to a point when that is 0.
    Cone,
    /// A ball.
    Sphere,
    /// A ring.
    Torus,
}

/// A primitive solid with its sizes (mm), in its own frame: centred on the origin, Y up.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// `width` along X, `height` along Y, `depth` along Z.
    Box { width: f64, height: f64, depth: f64 },
    /// Along Y.
    Cylinder { radius: f64, height: f64 },
    /// Along Y, `radius` at the bottom and `top_radius` at the top (0: a point).
    Cone { radius: f64, top_radius: f64, height: f64 },
    /// A ball about the origin.
    Sphere { radius: f64 },
    /// In the XZ plane: `radius` from the centre to the middle of the tube, `tube` the tube's radius.
    Torus { radius: f64, tube: f64 },
}

impl ShapeKind {
    /// The kind's name, its tag in a file, and for each parameter its label and its key in a file.
    pub(crate) fn describe(self) -> (&'static str, &'static str, &'static [(&'static str, &'static str)]) {
        match self {
            ShapeKind::Box => ("Box", "box", &[("Width", "width"), ("Height", "height"), ("Depth", "depth")]),
            ShapeKind::Cylinder => ("Cylinder", "cylinder", &[("Radius", "radius"), ("Height", "height")]),
            ShapeKind::Cone => ("Cone", "cone", &[("Radius", "radius"), ("Top radius", "top_radius"), ("Height", "height")]),
            ShapeKind::Sphere => ("Sphere", "sphere", &[("Radius", "radius")]),
            ShapeKind::Torus => ("Torus", "torus", &[("Radius", "radius"), ("Tube radius", "tube")]),
        }
    }

    pub(crate) const ALL: [ShapeKind; 5] = [ShapeKind::Box, ShapeKind::Cylinder, ShapeKind::Cone, ShapeKind::Sphere, ShapeKind::Torus];
}

impl Shape {
    /// Which primitive this is.
    pub fn kind(&self) -> ShapeKind {
        match self {
            Shape::Box { .. } => ShapeKind::Box,
            Shape::Cylinder { .. } => ShapeKind::Cylinder,
            Shape::Cone { .. } => ShapeKind::Cone,
            Shape::Sphere { .. } => ShapeKind::Sphere,
            Shape::Torus { .. } => ShapeKind::Torus,
        }
    }

    /// "Box", "Cylinder", "Cone", "Sphere" or "Torus".
    pub fn kind_name(&self) -> &'static str {
        self.kind().describe().0
    }

    /// A new shape of `kind` at a handy size, 30 to 52 mm across.
    pub fn default_of(kind: ShapeKind) -> Shape {
        match kind {
            ShapeKind::Box => Shape::Box { width: 40.0, height: 20.0, depth: 30.0 },
            ShapeKind::Cylinder => Shape::Cylinder { radius: 15.0, height: 40.0 },
            ShapeKind::Cone => Shape::Cone { radius: 15.0, top_radius: 0.0, height: 40.0 },
            ShapeKind::Sphere => Shape::Sphere { radius: 20.0 },
            ShapeKind::Torus => Shape::Torus { radius: 20.0, tube: 6.0 },
        }
    }

    /// Ordered (label, value) pairs for a properties panel, e.g. [("Width", 40.0), ("Height", 20.0), ("Depth", 30.0)].
    pub fn params(&self) -> Vec<(&'static str, f64)> {
        self.kind().describe().2.iter().map(|(label, _)| *label).zip(self.values()).collect()
    }

    /// The shape with parameter `index` set to `value`; None when the result would be invalid.
    pub fn with_param(&self, index: usize, value: f64) -> Option<Shape> {
        let mut values = self.values();
        *values.get_mut(index)? = value;
        Shape::from_values(self.kind(), &values).filter(Shape::is_valid)
    }

    /// Half the shape's extent along X, Y, Z in its local frame.
    pub fn half_extents(&self) -> [f64; 3] {
        match *self {
            Shape::Box { width, height, depth } => [0.5 * width, 0.5 * height, 0.5 * depth],
            Shape::Cylinder { radius, height } => [radius, 0.5 * height, radius],
            Shape::Cone { radius, top_radius, height } => [radius.max(top_radius), 0.5 * height, radius.max(top_radius)],
            Shape::Sphere { radius } => [radius; 3],
            Shape::Torus { radius, tube } => [radius + tube, tube, radius + tube],
        }
    }

    /// The shape's extent in mm along X, Y, Z in its local frame.
    pub fn size(&self) -> [f64; 3] {
        self.half_extents().map(|half| 2.0 * half)
    }

    /// The shape's exact volume in mm³.
    pub fn volume(&self) -> f64 {
        match *self {
            Shape::Box { width, height, depth } => width * height * depth,
            Shape::Cylinder { radius, height } => PI * radius * radius * height,
            Shape::Cone { radius, top_radius, height } => {
                (PI / 3.0) * (radius * radius + radius * top_radius + top_radius * top_radius) * height
            }
            Shape::Sphere { radius } => (4.0 / 3.0) * PI * radius.powi(3),
            Shape::Torus { radius, tube } => 2.0 * PI * PI * radius * tube * tube,
        }
    }

    /// The shape's exact surface area in mm².
    pub fn surface_area(&self) -> f64 {
        match *self {
            Shape::Box { width, height, depth } => 2.0 * (width * height + width * depth + height * depth),
            Shape::Cylinder { radius, height } => 2.0 * PI * radius * (radius + height),
            Shape::Cone { radius, top_radius, height } => {
                let slant = height.hypot(radius - top_radius);
                PI * (radius * radius + top_radius * top_radius + (radius + top_radius) * slant)
            }
            Shape::Sphere { radius } => 4.0 * PI * radius * radius,
            Shape::Torus { radius, tube } => 4.0 * PI * PI * radius * tube,
        }
    }

    /// The solid to build, in the shape's local frame (no placement).
    pub fn to_solid(&self) -> Solid {
        match *self {
            Shape::Box { width, height, depth } => Solid::Box { size: [width, height, depth] },
            Shape::Cylinder { radius, height } => Solid::Cylinder { radius, top_radius: radius, height },
            Shape::Cone { radius, top_radius, height } => Solid::Cylinder { radius, top_radius, height },
            Shape::Sphere { radius } => Solid::Sphere { radius },
            Shape::Torus { radius, tube } => Solid::Torus { radius, tube },
        }
    }

    /// The parameter values, in the order of [`Shape::params`].
    pub(crate) fn values(&self) -> Vec<f64> {
        match *self {
            Shape::Box { width, height, depth } => vec![width, height, depth],
            Shape::Cylinder { radius, height } => vec![radius, height],
            Shape::Cone { radius, top_radius, height } => vec![radius, top_radius, height],
            Shape::Sphere { radius } => vec![radius],
            Shape::Torus { radius, tube } => vec![radius, tube],
        }
    }

    /// The shape of `kind` with these parameter values; none when their count is wrong.
    pub(crate) fn from_values(kind: ShapeKind, values: &[f64]) -> Option<Shape> {
        Some(match (kind, values) {
            (ShapeKind::Box, &[width, height, depth]) => Shape::Box { width, height, depth },
            (ShapeKind::Cylinder, &[radius, height]) => Shape::Cylinder { radius, height },
            (ShapeKind::Cone, &[radius, top_radius, height]) => Shape::Cone { radius, top_radius, height },
            (ShapeKind::Sphere, &[radius]) => Shape::Sphere { radius },
            (ShapeKind::Torus, &[radius, tube]) => Shape::Torus { radius, tube },
            _ => return None,
        })
    }

    /// Whether the sizes describe a solid: finite, positive, a torus's tube thinner than its
    /// radius, a cone's top radius zero or more.
    pub(crate) fn is_valid(&self) -> bool {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        match *self {
            Shape::Box { width, height, depth } => positive(width) && positive(height) && positive(depth),
            Shape::Cylinder { radius, height } => positive(radius) && positive(height),
            Shape::Cone { radius, top_radius, height } => positive(radius) && positive(height) && top_radius.is_finite() && top_radius >= 0.0,
            Shape::Sphere { radius } => positive(radius),
            Shape::Torus { radius, tube } => positive(radius) && positive(tube) && tube < radius,
        }
    }
}
