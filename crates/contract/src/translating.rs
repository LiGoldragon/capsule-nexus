//! How the translator carries the Capsule's signal to its Nexus: as it was
//! read, nothing wrapped. The Nexus's socket keeps nobody out, so the caller
//! goes no further, and every answer the Nexus gives is one of the
//! contracts' outputs.

use shared_translator::Caller;
use translator_contract::{Answered, Enveloping, NexusFailure};

impl Enveloping for crate::signal::Input {
    type Caller = Caller;
    type Input = crate::signal::Input;
    type Response = crate::signal::Output;

    fn enveloped(_caller: Caller, input: Self::Input) -> Self {
        input
    }
}

impl Answered for crate::signal::Output {
    type Output = crate::signal::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        Ok(response)
    }
}

impl Enveloping for crate::meta::Input {
    type Caller = Caller;
    type Input = crate::meta::Input;
    type Response = crate::meta::Output;

    fn enveloped(_caller: Caller, input: Self::Input) -> Self {
        input
    }
}

impl Answered for crate::meta::Output {
    type Output = crate::meta::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        Ok(response)
    }
}
