#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Start_Data {
    pub pane: signal_capsule_nexus::Pane,
    pub command: signal_capsule_nexus::Command,
    pub label: signal_capsule_nexus::Label,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Prompt_Data {
    pub pane: signal_capsule_nexus::Pane,
    pub text: signal_capsule_nexus::Text,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Press_Data {
    pub pane: signal_capsule_nexus::Pane,
    pub keys: signal_capsule_nexus::Keys,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(meta_signal_capsule_nexus::Set),
    Create(signal_capsule_nexus::Workspace),
    Start(Start_Data),
    Prompt(Prompt_Data),
    Press(Press_Data),
    Close(signal_capsule_nexus::Pane),
    List(signal_capsule_nexus::Session),
    Subscribe(signal_capsule_nexus::Session),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Configured_Data {
    pub set: meta_signal_capsule_nexus::Set,
    pub keeper: meta_signal_capsule_nexus::Keeper,
    pub readiness: meta_signal_capsule_nexus::Readiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(Configured_Data),
    Created(signal_capsule_nexus::Outcome),
    Started(signal_capsule_nexus::Outcome),
    Prompted(signal_capsule_nexus::Outcome),
    Pressed(signal_capsule_nexus::Outcome),
    Closed(signal_capsule_nexus::Outcome),
    Listed(signal_capsule_nexus::Outcome),
    Subscribed(signal::Frame<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>),
    ConfigureRefused(meta_signal_capsule_nexus::ConfigurationRefusal),
    SubscribeRefused(signal_capsule_nexus::Outcome),
    Unobserved(nexus::Unobserved),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(
        &self,
        set: &meta_signal_capsule_nexus::Set,
    ) -> core::result::Result<Configured_Data, Output>;
    fn create(
        &self,
        workspace: &signal_capsule_nexus::Workspace,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn start(
        &self,
        start: &Start_Data,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn prompt(
        &self,
        prompt: &Prompt_Data,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn press(
        &self,
        press: &Press_Data,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn close(
        &self,
        pane: &signal_capsule_nexus::Pane,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn list(
        &self,
        session: &signal_capsule_nexus::Session,
    ) -> core::result::Result<signal_capsule_nexus::Outcome, Output>;
    fn subscribe(
        &self,
        session: &signal_capsule_nexus::Session,
    ) -> core::result::Result<
        signal::Stream<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>,
        Output,
    >;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Configure(carried) => {
                Answer::Once(
                    nexus
                        .configure(carried)
                        .map_or_else(|refusal| refusal, Output::Configured),
                )
            }
            Input::Create(carried) => {
                Answer::Once(
                    nexus.create(carried).map_or_else(|refusal| refusal, Output::Created),
                )
            }
            Input::Start(carried) => {
                Answer::Once(
                    nexus.start(carried).map_or_else(|refusal| refusal, Output::Started),
                )
            }
            Input::Prompt(carried) => {
                Answer::Once(
                    nexus
                        .prompt(carried)
                        .map_or_else(|refusal| refusal, Output::Prompted),
                )
            }
            Input::Press(carried) => {
                Answer::Once(
                    nexus.press(carried).map_or_else(|refusal| refusal, Output::Pressed),
                )
            }
            Input::Close(carried) => {
                Answer::Once(
                    nexus.close(carried).map_or_else(|refusal| refusal, Output::Closed),
                )
            }
            Input::List(carried) => {
                Answer::Once(
                    nexus.list(carried).map_or_else(|refusal| refusal, Output::Listed),
                )
            }
            Input::Subscribe(carried) => {
                nexus.subscribe(carried).map_or_else(Answer::Once, Answer::Subscribed)
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-8126076605647246824i64),
    &[
        ::meta_signal_capsule_nexus::DIGEST,
        ::signal_capsule_nexus::DIGEST,
        ::nexus::DIGEST,
    ],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
