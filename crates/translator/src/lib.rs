//! The shared translator serves Capsule's two calls and its native emission.
use capsule_nexus_wire::CapsuleNexus;
use translator_serving::Translator;

pub struct CapsuleTranslator;

impl Translator for CapsuleTranslator {
    type Component = CapsuleNexus;
}

#[cfg(feature = "text")]
impl translator_serving::Translating for CapsuleTranslator {
    type PublicCall = capsule_nexus_wire::public_call::Input;
    type MetaCall = capsule_nexus_wire::meta_call::Input;
    type Emission = emission_capsule_nexus::Emission;
}
