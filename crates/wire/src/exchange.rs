//! Both Capsule Nexus sockets speak `signal`'s exchange layer, which
//! `nexus-exchange` frames and `nexus-serving` serves.
//!
//! The query of every exchange is the Call with its Caller:
//! `public_call::Input` on the public socket, `meta_call::Input` on the meta
//! socket. Each greets with the digest of its own authored source.

use crate::{meta_call, meta_payload, public_call, public_payload};
use shared_translator::Caller;
use signal::Contracted;
use translator_contract::{Answered, Enveloping, NexusFailure};

/// The authored source of the public call contract, whose digest greets the
/// public socket.
pub const PUBLIC_CALL_ETHOS: &str = include_str!("../ethos/public-call.ethos");

/// The authored source of the meta call contract, whose digest greets the
/// meta socket.
pub const META_CALL_ETHOS: &str = include_str!("../ethos/meta-call.ethos");

impl Contracted for crate::public_call::Input {
    const CONTRACT_SOURCE: &'static str = PUBLIC_CALL_ETHOS;
}

impl Contracted for crate::meta_call::Input {
    const CONTRACT_SOURCE: &'static str = META_CALL_ETHOS;
}

impl Enveloping for public_call::Input {
    type Caller = Caller;
    type Input = signal_capsule_nexus::Input;
    type Response = public_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        public_call::Input::Call(public_call::Call_Data {
            caller,
            public_input: public_payload::Input(input),
        })
    }
}

impl Answered for public_call::Output {
    type Output = signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        match response {
            public_call::Output::Answered(output) => Ok(output.0),
            public_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

impl Enveloping for meta_call::Input {
    type Caller = Caller;
    type Input = meta_signal_capsule_nexus::Input;
    type Response = meta_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        let meta_signal_capsule_nexus::Input::Configure(setting) = input;
        meta_call::Input::Call(meta_call::Call_Data {
            caller,
            meta_input: meta_payload::Input(core_meta_capsule_nexus::Input::Configure(setting)),
        })
    }
}

impl Answered for meta_call::Output {
    type Output = meta_signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        match response {
            meta_call::Output::Answered(output) => Ok(match output.0 {
                core_meta_capsule_nexus::Output::Configured(configured) => {
                    meta_signal_capsule_nexus::Output::Configured(
                        meta_signal_capsule_nexus::Configured_Data {
                            set: configured.set,
                            keeper: configured.keeper,
                            readiness: configured.readiness,
                        },
                    )
                }
                core_meta_capsule_nexus::Output::ConfigureRefused(refusal) => {
                    meta_signal_capsule_nexus::Output::ConfigureRefused(refusal)
                }
            }),
            meta_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_call_contracts_greet_with_different_digests() {
        assert_ne!(
            crate::public_call::Input::contract_digest(),
            crate::meta_call::Input::contract_digest()
        );
    }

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
}
