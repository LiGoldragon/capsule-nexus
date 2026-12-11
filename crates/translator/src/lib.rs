//! The Capsule text front and emission adapter. Shared translator crates
//! provide the serving and CLI entry points; the generated Herdr call owns
//! its execution operands and supplies its outcome.

pub mod server;
pub use nexus_exchange::lane as transport;
pub use server::CapsuleTranslator;
