//! Entry to Edit Sketch, including a Hole's existing positions.
use super::*;

macro_rules! choices {
    ($name:ident, $($choice:ident),*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum $name { $($choice),* }
        #[cfg(test)]
        impl $name { const ALL: &'static [Self] = &[$(Self::$choice),*]; }
    }
}
choices!(Entry, Toolbar, Row, Name, SketchMenu, FeatureMenu, Points);
choices!(Answer, Free, Waiting, Solved, Lost, Rolled);

#[cfg(test)]
mod tests;
