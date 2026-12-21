//! Take the same final answer as the window, after any preview or retry.
use solid_engine::Mesh;
use solid_model::{Document, ItemId};
use std::sync::Arc;

#[path = "../../../engine/tests/support/display.rs"]
mod display;

pub fn final_body(d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    display::final_body(id, d.tagged_solid_of(id).ok_or("no solid")?)
}
