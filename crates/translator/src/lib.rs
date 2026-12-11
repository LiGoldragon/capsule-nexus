//! The Capsule Nexus's translator: the translator library, the code
//! generated from the Capsule's Emission, and one function for its one
//! emission, the herdr call (`herdr`). The sockets and the text are the
//! library's and the serving's every translator shares; the CLIs are the
//! client end every translator shares (`translator-client`).

pub mod generated {
    pub mod argument;
}
mod herdr;
pub use nexus_exchange::lane as transport;

/// The Capsule Nexus's translator. It keeps nothing: the herdr it calls and
/// the bounds each call runs within reach it inside the emission, from the
/// Nexus that keeps them.
pub struct CapsuleTranslator;

#[cfg(feature = "text")]
impl translator_library::Translating for CapsuleTranslator {
    type Component = capsule_nexus_wire::CapsuleNexus;
    type PublicCall = capsule_nexus_wire::public_call::Input;
    type MetaCall = capsule_nexus_wire::meta_call::Input;
    type Emission = emission_capsule_nexus::Emission;
    type Outcome = emission_capsule_nexus::Outcome;

    fn emitted(&self, emission: emission_capsule_nexus::Emission) -> emission_capsule_nexus::Outcome {
        use emission_capsule_nexus::Emittable;
        emission.emit(self)
    }
}
