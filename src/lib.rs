//! Doctor Dreamer's Mark Down Reader — library crate.
//!
//! Pure, GUI-free logic lives here so it can be unit- and integration-tested
//! without spinning up a window. The binary (`src/main.rs` + `src/app.rs`)
//! depends on this crate for everything except the egui glue.

pub mod document;
pub mod links;
pub mod pagination;
