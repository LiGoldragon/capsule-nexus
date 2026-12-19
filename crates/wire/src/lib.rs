//! The Capsule Nexus's own wire: its name and the name of the file its
//! configuration is kept in. Its calls are the signal itself, the public and
//! the meta contracts of `capsule-contract`, nothing wrapped. The exchange
//! layer, the lanes and the admission they share are every Nexus's, in
//! `nexus-exchange`, and the bootstrap a Nexus starts with is every Nexus's,
//! in `nexus-serving`.

pub mod configuration;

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

#[cfg(test)]
mod tests {
    #[test]
    fn sockets_are_named_after_the_capsule_nexus() {
        let names = crate::socket_names();
        assert_eq!(names.public_nexus_socket.0, "capsule.sock");
        assert_eq!(names.meta_nexus_socket.0, "capsule-meta.sock");
        assert_eq!(names.public_translator_socket.0, "capsule-translator.sock");
        assert_eq!(
            names.meta_translator_socket.0,
            "capsule-meta-translator.sock"
        );
    }

    #[test]
    fn the_configuration_file_is_named_for_the_capsule() {
        assert_eq!(
            crate::CONFIGURATION_FILE_NAME,
            "capsule-configuration.signal"
        );
    }
}
