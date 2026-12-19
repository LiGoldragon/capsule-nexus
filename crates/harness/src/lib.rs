//! The harness library's stand-in: the `Launch` a harness is begun or resumed
//! with, declared in Ethos and generated whole. The generated file is the
//! `library` namespace; its items are exposed at this crate's root.

#[path = "generated/library.rs"]
mod library;

pub use library::*;
