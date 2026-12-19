//! The Capsule Nexus's own wire: its call contracts, its name and the name of
//! the file its configuration is kept in. The exchange layer, the lanes and
//! the admission they share are every Nexus's, in `nexus-exchange`, and the
//! bootstrap a Nexus starts with is every Nexus's, in `nexus-serving`.

pub mod configuration;
pub mod exchange;
pub mod meta_call;
pub mod meta_payload;
pub mod public_call;
pub mod public_payload;

pub use nexus_exchange::ValidAdmission;

use nexus_exchange::{ComponentName, ComponentTitle, Named, SocketNaming};

/// The Capsule Nexus, which its sockets are named after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapsuleNexus;

impl Named for CapsuleNexus {
    fn name() -> ComponentName {
        ComponentName("capsule".into())
    }

    fn title() -> ComponentTitle {
        ComponentTitle("Capsule Nexus".into())
    }
}

pub fn socket_names() -> nexus_exchange::SocketNames {
    CapsuleNexus::name().socket_names()
}

/// The name of the file, in the place's state directory, that holds the
/// Nexus's configuration: an archive of `capsule::matrix::Configuration`.
pub const CONFIGURATION_FILE_NAME: &str = "capsule-configuration.signal";
