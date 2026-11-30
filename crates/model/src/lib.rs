//! solid-model: the document.
//!
//! A [`Document`] is an ordered list of [`Item`]s, each a [`Shape`] with a placement, a name, a
//! colour and a visible flag. Every edit goes through a `Document` method, so undo and redo are
//! automatic. Documents save to and open from versioned JSON.
//!
//! Units are millimetres and Y is up. Rotations are degrees, applied about X, then Y, then Z, as
//! in `solid-engine`.

#![forbid(unsafe_code)]

mod document;
mod file;
mod shape;

#[cfg(test)]
mod tests;

pub use document::{Document, Item, ItemId};
pub use shape::{Shape, ShapeKind};
