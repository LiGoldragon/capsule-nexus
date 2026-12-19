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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Program(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Program {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Milliseconds(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Herdr {
    pub program: Program,
    pub milliseconds: Milliseconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Session(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Session {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PaneId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PaneId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Pane {
    pub session: Session,
    pub pane_id: PaneId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Directory(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Directory {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Harness {
    Claude,
    Codex,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum QuintupleEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SextupleEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
    Ultra,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Model {
    Fable(QuintupleEffort),
    Opus(QuintupleEffort),
    Sonnet(QuintupleEffort),
    Haiku(QuintupleEffort),
    Astra(SextupleEffort),
    Sol(SextupleEffort),
    Luna(QuintupleEffort),
    Terra(SextupleEffort),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModelId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModelId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Latest {
    pub model: Model,
    pub model_id: ModelId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Latests(pub alloc::vec::Vec<Latest>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Key {
    Escape,
    Enter,
    Tab,
    Up,
    Down,
    ControlC,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Known {
    pub pane: Pane,
    pub harness: Harness,
    pub thread_name_option: core::option::Option<loom::ThreadName>,
    pub model_option: core::option::Option<Model>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Start_Data {
    pub session: Session,
    pub thread_name: loom::ThreadName,
    pub harness: Harness,
    pub model: Model,
    pub directory: Directory,
    pub launch_option: core::option::Option<harness::Launch>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Prompt_Data {
    pub pane: Pane,
    pub message: message::signal::Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Press_Data {
    pub pane: Pane,
    pub key_vector: alloc::vec::Vec<Key>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Start(Start_Data),
    Prompt(Prompt_Data),
    Press(Press_Data),
    Close(Pane),
    List(Session),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Started(Pane),
    Prompted,
    Pressed,
    Closed,
    Listed(alloc::vec::Vec<Known>),
    Unstarted(i64),
    Unprompted(i64),
    Unpressed(i64),
    Unclosed(i64),
    Unlisted(i64),
    Unlaunchable,
    Unobserved(nexus::Unobserved),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn start(&self, start: &Start_Data) -> core::result::Result<Pane, Output>;
    fn prompt(&self, prompt: &Prompt_Data) -> core::result::Result<(), Output>;
    fn press(&self, press: &Press_Data) -> core::result::Result<(), Output>;
    fn close(&self, pane: &Pane) -> core::result::Result<(), Output>;
    fn list(
        &self,
        session: &Session,
    ) -> core::result::Result<alloc::vec::Vec<Known>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Start(carried) => {
                nexus.start(carried).map_or_else(|refusal| refusal, Output::Started)
            }
            Input::Prompt(carried) => {
                nexus
                    .prompt(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Prompted)
            }
            Input::Press(carried) => {
                nexus.press(carried).map_or_else(|refusal| refusal, |()| Output::Pressed)
            }
            Input::Close(carried) => {
                nexus.close(carried).map_or_else(|refusal| refusal, |()| Output::Closed)
            }
            Input::List(carried) => {
                nexus.list(carried).map_or_else(|refusal| refusal, Output::Listed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Program {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7926751743053646239i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Milliseconds {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5500609021615678364i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Herdr {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5579904396603059327i64),
        &[
            <Program as ::signal::Contracted>::CONTRACT_DIGEST,
            <Milliseconds as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Session {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7707310017877023017i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PaneId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2611628895501938966i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Pane {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3030739421021722429i64),
        &[
            <Session as ::signal::Contracted>::CONTRACT_DIGEST,
            <PaneId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Directory {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2641942627394913384i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Harness {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3247827402871349045i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for QuintupleEffort {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8733112954738492728i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SextupleEffort {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1709339049934363051i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Model {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3139422150474090585i64),
        &[
            <QuintupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <QuintupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <QuintupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <QuintupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <SextupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <SextupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <QuintupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
            <SextupleEffort as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModelId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5024151111350522495i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Latest {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5631294259574509972i64),
        &[
            <Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModelId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Latests {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4865262663297833852i64),
        &[<Latest as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Key {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6623982728873008610i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Known {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-279995318454215269i64),
        &[
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <Harness as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <Model as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7397101075576506449i64),
        &[
            <Session as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <Harness as ::signal::Contracted>::CONTRACT_DIGEST,
            <Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Launch as ::signal::Contracted>::CONTRACT_DIGEST,
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <::message::signal::Message as ::signal::Contracted>::CONTRACT_DIGEST,
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <Key as ::signal::Contracted>::CONTRACT_DIGEST,
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <Session as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5271026837142880155i64),
        &[
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <Known as ::signal::Contracted>::CONTRACT_DIGEST,
            <::nexus::Unobserved as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
