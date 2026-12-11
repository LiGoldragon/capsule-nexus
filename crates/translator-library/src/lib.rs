//! The translator library, the same for every Nexus.
//!
//! A translator is three things: this library, the code generated from its
//! Nexus's Emission, and one function for each emission, which makes its
//! call. The library holds what every translator does. Its kinds are what an
//! emission that calls a program carries: the [`Program`] and the [`Bounds`]
//! the call runs within, both values a person sets on the Nexus's meta
//! socket, kept by the Nexus and carried to the translator inside the
//! emission. A translator keeps nothing.
//!
//! [`Callable`] calls a program within its bounds and hands back what it
//! returned. [`Enveloping`] and [`Answered`] are the call a Nexus socket
//! answers, as its wire declares it. [`Translating`] is the whole of what a
//! Nexus's translator names: its Nexus, its two calls and its emission; and
//! [`TranslatorRunning`] runs it, on the sockets and the text every
//! translator shares (`translator-serving`).
//!
//! The kinds declared in `ethos/calling.ethos` are generated into
//! `src/generated/calling.rs` by ethos-zero; the flake's check refuses a
//! committed generation that differs from what the source generates.

#[cfg(feature = "calling")]
mod calling;
mod envelope;
#[rustfmt::skip]
#[path = "generated/calling.rs"]
mod generated;
#[cfg(feature = "text")]
mod translating;

#[cfg(feature = "calling")]
pub use calling::{Bounding, Callable, Returned, Unreturned};
pub use envelope::{Answered, Enveloping};
pub use generated::{Bounds, NexusFailure, OutputLimit, Program, Timeout};
#[cfg(feature = "text")]
pub use translating::{StartedTextBudget, StartedTranslator, Translating, TranslatorRunning};
