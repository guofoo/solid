//! Run the same recipes bare here and as tagged features in solid-model.
mod places;
mod table;

fn try_input(recipe: solid_engine::Solid) -> Option<solid_engine::Solid> {
    Some(recipe)
}
