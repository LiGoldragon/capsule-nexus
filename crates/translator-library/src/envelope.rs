//! The call a Nexus socket answers.
//!
//! Each Nexus declares, in its wire, the call its public socket answers and
//! the call its meta socket answers: one input of a contract with the Caller
//! it came from, answered with the contract's output or the Nexus's failure.
//! The shape is every Nexus's; these two traits say it once, so the library
//! carries any contract's input to its Nexus and reads its answer back.

use shared_translator::Caller;

use crate::generated::NexusFailure;

/// A call: one input of a contract, with the Caller it came from.
pub trait Enveloping: Sized {
    /// The contract's input the call carries.
    type Input;
    /// What the socket answers the call with.
    type Response: Answered;

    /// The call carrying `input` for `caller`.
    fn enveloped(caller: Caller, input: Self::Input) -> Self;
}

/// What a Nexus socket answers a call with.
pub trait Answered {
    /// The contract's output the answer carries.
    type Output;

    /// The output answered, or the failure the Nexus answered with.
    fn answered(self) -> Result<Self::Output, NexusFailure>;
}
