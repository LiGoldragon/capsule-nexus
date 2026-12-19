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
pub struct WorkspaceCreate_Data {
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
pub struct PaneReport_Data {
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
pub struct AgentStart_Data {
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
pub struct AgentPrompt_Data {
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
pub struct SendKeys_Data {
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
pub struct PaneClose_Data {
    pub herdr: super::signal::Herdr,
    pub pane: super::signal::Pane,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentList_Data {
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
    WorkspaceCreate(WorkspaceCreate_Data),
    PaneReport(PaneReport_Data),
    AgentStart(AgentStart_Data),
    AgentPrompt(AgentPrompt_Data),
    SendKeys(SendKeys_Data),
    PaneClose(PaneClose_Data),
    AgentList(AgentList_Data),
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
impl Emitted for WorkspaceCreate_Data {
    type Outcome = Creating_Data;
}
#[rustfmt::skip]
impl Emitted for PaneReport_Data {
    type Outcome = Reporting_Data;
}
#[rustfmt::skip]
impl Emitted for AgentStart_Data {
    type Outcome = Starting_Data;
}
#[rustfmt::skip]
impl Emitted for AgentPrompt_Data {
    type Outcome = Prompting_Data;
}
#[rustfmt::skip]
impl Emitted for SendKeys_Data {
    type Outcome = Pressing_Data;
}
#[rustfmt::skip]
impl Emitted for PaneClose_Data {
    type Outcome = Closing_Data;
}
#[rustfmt::skip]
impl Emitted for AgentList_Data {
    type Outcome = Listing_Data;
}
