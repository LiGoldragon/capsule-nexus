//! Capsule's text and emission sockets use the shared translator serving.

pub use nexus_exchange::lane as transport;

pub struct CapsuleTranslator;

#[cfg(feature = "text")]
impl translator_serving::Translating for CapsuleTranslator {
    type Component = capsule_nexus_wire::CapsuleNexus;
    type PublicCall = capsule_nexus_wire::public_call::Input;
    type MetaCall = capsule_nexus_wire::meta_call::Input;
    type Emission = emission_capsule_nexus::Emission;
}
