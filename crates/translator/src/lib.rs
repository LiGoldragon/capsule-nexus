//! The shared translator serves Capsule's two calls and its native emission.
use capsule_nexus_wire::CapsuleNexus;
use translator_serving::Translator;

pub struct CapsuleTranslator;

impl Translator for CapsuleTranslator {
    type Component = CapsuleNexus;
}

#[cfg(feature = "text")]
impl translator_serving::Translating for CapsuleTranslator {
    type PublicCall = capsule::signal::Input;
    type MetaCall = capsule::meta::Input;
    type Emission = capsule::emission::Emission;
}
