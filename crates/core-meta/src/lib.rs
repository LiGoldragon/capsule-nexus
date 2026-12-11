mod generated;
pub use generated::*;

/// The generated internal meta contract source.
pub const ETHOS: &str = include_str!("../ethos/core-meta.ethos");

impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = ETHOS;
}
