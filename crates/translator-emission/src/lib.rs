//! The part of a translator that runs a typed effect. There are no Nexus
//! contracts, socket names, external program names or argument words here.

mod process;

pub use process::{Captured, ProcessCall, RunError};

/// An effect with all its operands, including configuration, already bound.
pub trait Emittable {
    type Outcome;

    fn emit(&self) -> Self::Outcome;
}
