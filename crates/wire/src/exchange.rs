//! Both Capsule Nexus sockets speak `signal`'s exchange layer, which
//! `nexus-exchange` frames and `nexus-serving` serves.
//!
//! The query of every exchange is the Call with its Caller:
//! `public_call::Input` on the public socket, `meta_call::Input` on the meta
//! socket. Each greets with the digest of its own authored source.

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

/// The public call carries one input of the public contract, and is answered
/// with the contract's output or the Nexus's failure.
impl Enveloping for crate::public_call::Input {
    type Input = signal_capsule_nexus::Input;
    type Response = crate::public_call::Output;

    fn enveloped(caller: Caller, input: signal_capsule_nexus::Input) -> Self {
        Self::Call(crate::public_call::Call_Data {
            caller,
            public_input: crate::public_payload::Input(input),
        })
    }
}

impl Answered for crate::public_call::Output {
    type Output = signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<signal_capsule_nexus::Output, NexusFailure> {
        match response {
            Self::Answered(output) => Ok(output.0),
            Self::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

/// The meta call carries one input of the meta contract, whole: the Nexus
/// keeps every setting.
impl Enveloping for crate::meta_call::Input {
    type Input = meta_signal_capsule_nexus::Input;
    type Response = crate::meta_call::Output;

    fn enveloped(caller: Caller, input: meta_signal_capsule_nexus::Input) -> Self {
        Self::Call(crate::meta_call::Call_Data {
            caller,
            meta_input: crate::meta_payload::Input(input),
        })
    }
}

impl Answered for crate::meta_call::Output {
    type Output = meta_signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<meta_signal_capsule_nexus::Output, NexusFailure> {
        match response {
            Self::Answered(output) => Ok(output.0),
            Self::Failed(message) => Err(NexusFailure(message)),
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
