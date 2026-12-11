//! A Nexus's translator, whole.
//!
//! What a translator names is its Nexus, the two calls its Nexus's sockets
//! answer, and its emission; what it writes is what it does for an emission.
//! Everything else is here once: every input, ordinary and meta, is read from
//! text and carried whole to the Nexus, every answer written back as text,
//! and every emission answered with its outcome. A translator keeps no
//! setting, so it splits no meta input, merges nothing into an answer, and is
//! ready from its start; the text it reads is bounded by the limits it was
//! started with.

use datom_codec::{Composing, Datomizable};
use nexus_exchange::Named;
use shared_translator::Caller;
use signal::Signalizable;
use translator_serving::{
    BootstrapReading, EmissionAnswering, EmissionRestoring, MetaTranslating, NexusCalling,
    PublicTranslating, Settling, TextBudgeting, Translator, TranslatorBootstrap,
    TranslatorServing, ValidTextBudget,
};

use crate::envelope::{Answered, Enveloping};

/// What a Nexus socket answers `Call` with.
type Response<Call> = <Call as Enveloping>::Response;

/// The contract's output a `Call` is answered with.
type Output<Call> = <Response<Call> as Answered>::Output;

/// What a Nexus's translator names, and the one thing it writes.
pub trait Translating: Send + Sync + 'static {
    /// The Nexus it speaks for, whose name gives the sockets.
    type Component: Named;
    /// The call the Nexus's public socket answers, carrying the public
    /// contract's input.
    type PublicCall: Enveloping<Input: Composing, Response: Answered<Output: Datomizable>>
        + NexusCalling<Response<Self::PublicCall>>;
    /// The call the Nexus's meta socket answers, carrying the meta
    /// contract's input.
    type MetaCall: Enveloping<Input: Composing, Response: Answered<Output: Datomizable>>
        + NexusCalling<Response<Self::MetaCall>>;
    /// The emission, as the Nexus sends it.
    type Emission: EmissionRestoring;
    /// The outcome of an emission, sent back.
    type Outcome: Signalizable;

    /// Does what the emission asks: each emission's own function.
    fn emitted(&self, emission: Self::Emission) -> Self::Outcome;
}

/// The text limits a translator was started with, which it reads within.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartedTextBudget(pub ValidTextBudget);

impl TextBudgeting for StartedTextBudget {
    fn text_budget(&self) -> ValidTextBudget {
        self.0
    }
}

/// A translator as it runs: the Nexus's own translator, which names its parts
/// and writes its emissions' functions, and the text limits its bootstrap
/// gave it.
pub struct StartedTranslator<Own> {
    pub own: Own,
    pub text_budget: StartedTextBudget,
}

impl<Own: Translating> Translator for StartedTranslator<Own> {
    type Component = Own::Component;
    type Ready = StartedTextBudget;

    /// A translator keeps no setting, so it awaits none.
    fn ready(&self) -> Option<StartedTextBudget> {
        Some(self.text_budget)
    }
}

impl<Own: Translating> PublicTranslating for StartedTranslator<Own> {
    type PublicInput = <Own::PublicCall as Enveloping>::Input;
    type PublicOutput = Output<Own::PublicCall>;
    type PublicCall = Own::PublicCall;
    type PublicResponse = Response<Own::PublicCall>;

    fn public_call(caller: Caller, input: Self::PublicInput) -> Self::PublicCall {
        Own::PublicCall::enveloped(caller, input)
    }

    fn public_answered(
        response: Self::PublicResponse,
    ) -> Result<Self::PublicOutput, translator_serving::NexusFailure> {
        response
            .answered()
            .map_err(|failure| translator_serving::NexusFailure(failure.0))
    }
}

impl<Own: Translating> MetaTranslating for StartedTranslator<Own> {
    type MetaInput = <Own::MetaCall as Enveloping>::Input;
    type MetaOutput = Output<Own::MetaCall>;
    type NexusMetaInput = Self::MetaInput;
    type MetaCall = Own::MetaCall;
    type MetaResponse = Response<Own::MetaCall>;

    /// Every meta input is the Nexus's, whole.
    fn settle(&self, input: Self::MetaInput) -> Settling<Self::MetaOutput, Self::MetaInput> {
        Settling::Forwarded(input)
    }

    fn meta_call(caller: Caller, input: Self::MetaInput) -> Self::MetaCall {
        Own::MetaCall::enveloped(caller, input)
    }

    /// The Nexus's answer, as it stands.
    fn meta_answered(
        &self,
        response: Self::MetaResponse,
    ) -> Result<Self::MetaOutput, translator_serving::NexusFailure> {
        response
            .answered()
            .map_err(|failure| translator_serving::NexusFailure(failure.0))
    }

    /// A translator answers no meta input itself, so it announces nothing.
    fn announced(&self, _answered: &Self::MetaOutput) -> Option<Self::MetaOutput> {
        None
    }
}

impl<Own: Translating> EmissionAnswering for StartedTranslator<Own> {
    type Emission = Own::Emission;
    type Outcome = Own::Outcome;

    fn emitted(&self, _ready: &StartedTextBudget, emission: Self::Emission) -> Self::Outcome {
        self.own.emitted(emission)
    }
}

/// A translator's whole run, the body of its `main`.
pub trait TranslatorRunning: Translating + Sized {
    /// Reads the one bootstrap frame the pair launcher writes on standard
    /// input and serves both translator sockets of the place it names. It
    /// returns only when the ordinary listener fails.
    fn run(self) -> Result<(), Box<dyn std::error::Error>>;
}

impl<Own: Translating> TranslatorRunning for Own {
    fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let bootstrap = TranslatorBootstrap::read_standard_input()?;
        let text_budget = StartedTextBudget(ValidTextBudget::try_from(&bootstrap.text_limits)?);
        StartedTranslator {
            own: self,
            text_budget,
        }
        .serve(&bootstrap)?;
        Ok(())
    }
}
