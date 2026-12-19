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
pub struct WorkspaceCreate {
    pub herdr: super::signal::Herdr,
    pub session: super::signal::Session,
    pub directory: super::signal::Directory,
    pub thread_name: loom::ThreadName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PaneReport {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
    pub thread_name: loom::ThreadName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentStart {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
    pub harness: super::signal::Harness,
    pub model: super::signal::Model,
    pub model_id: super::signal::ModelId,
    pub launch_option: core::option::Option<harness::Launch>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentPrompt {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
    pub message: message::signal::Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendKeys {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
    pub key_vector: alloc::vec::Vec<super::signal::Key>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PaneClose {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentList {
    pub herdr: super::signal::Herdr,
    pub session: super::signal::Session,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Emission {
    WorkspaceCreate(WorkspaceCreate),
    PaneReport(PaneReport),
    AgentStart(AgentStart),
    AgentPrompt(AgentPrompt),
    SendKeys(SendKeys),
    PaneClose(PaneClose),
    AgentList(AgentList),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Creating_Data {
    Created(super::signal::Pane),
    Uncreated(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Reporting_Data {
    Reported,
    Unreported(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Starting_Data {
    Started,
    Unstarted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Prompting_Data {
    Prompted,
    Unprompted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Pressing_Data {
    Pressed,
    Unpressed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Closing_Data {
    Closed,
    Unclosed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Listing_Data {
    Listed(alloc::vec::Vec<super::signal::Known>),
    Unlisted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Creating(Creating_Data),
    Reporting(Reporting_Data),
    Starting(Starting_Data),
    Prompting(Prompting_Data),
    Pressing(Pressing_Data),
    Closing(Closing_Data),
    Listing(Listing_Data),
}
#[rustfmt::skip]
pub trait Emitted {
    type Outcome;
}
#[rustfmt::skip]
impl Emitted for WorkspaceCreate {
    type Outcome = Creating_Data;
}
#[rustfmt::skip]
impl Emitted for PaneReport {
    type Outcome = Reporting_Data;
}
#[rustfmt::skip]
impl Emitted for AgentStart {
    type Outcome = Starting_Data;
}
#[rustfmt::skip]
impl Emitted for AgentPrompt {
    type Outcome = Prompting_Data;
}
#[rustfmt::skip]
impl Emitted for SendKeys {
    type Outcome = Pressing_Data;
}
#[rustfmt::skip]
impl Emitted for PaneClose {
    type Outcome = Closing_Data;
}
#[rustfmt::skip]
impl Emitted for AgentList {
    type Outcome = Listing_Data;
}
#[rustfmt::skip]
impl ::signal::Contracted for WorkspaceCreate {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2079450550936160090i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Session as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PaneReport {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7889253427312210962i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for AgentStart {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4452761392635269415i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Harness as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::ModelId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Launch as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for AgentPrompt {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5331155323675399069i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <::message::signal::Message as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SendKeys {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6017699810515015263i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Key as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PaneClose {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6624887762878756691i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for AgentList {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6703481485795156116i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Session as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Emission {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(119674961153856131i64),
        &[
            <WorkspaceCreate as ::signal::Contracted>::CONTRACT_DIGEST,
            <PaneReport as ::signal::Contracted>::CONTRACT_DIGEST,
            <AgentStart as ::signal::Contracted>::CONTRACT_DIGEST,
            <AgentPrompt as ::signal::Contracted>::CONTRACT_DIGEST,
            <SendKeys as ::signal::Contracted>::CONTRACT_DIGEST,
            <PaneClose as ::signal::Contracted>::CONTRACT_DIGEST,
            <AgentList as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Outcome {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1877130504695679432i64),
        &[
            <super::signal::Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Known as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
