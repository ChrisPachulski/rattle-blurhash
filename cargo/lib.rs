//! Blurhash placeholders with no dependencies: blurhash 0.2.3 under the same names.
//!
//! Programs switch with `use rattle_blurhash as blurhash;`. The code is ported from that crate
//! (see NOTICE) and checked against it by `oracle/`.

// Written by twins.pl from src/lib.rt: change that one.

mod base83;
#[path = "../src/error.rs"]
mod error;
mod hash;
mod image;
mod lanes;
#[path = "../src/tables.rs"]
mod tables;
#[path = "../src/tests.rs"]
#[cfg(test)]
mod tests;
#[doc(hidden)]
pub mod util;

pub use error::Error;
pub use image::{decode, decode_into, encode};
