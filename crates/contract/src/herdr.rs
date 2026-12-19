//! Every word herdr is called by, and every word it answers with: the
//! translator's alone. An emission is one herdr process call,
//! `<Herdr> --session <session> <verb…>`, run and waited on. What herdr
//! answered is read into a type of this module's own, turned into the
//! outcome the Nexus matches on, and dropped. A call has no time limit: no
//! setting gives one.
//!
//! How a herdr call ends:
//! - herdr exits `0`: the emission's own outcome, read from its reply where
//!   the outcome carries something;
//! - herdr exits other than `0`: the emission's `Un…` outcome, carrying
//!   herdr's exit status, and no other number;
//! - herdr cannot be run: no outcome, `Unobserved.Rejected.Unadmitted`, as
//!   nothing was done;
//! - herdr exits `0` with a reply that cannot be read, or is ended by a
//!   signal: no outcome, `Unobserved.Unanswered`, as the call may have been
//!   made.
//!
//! The shared translator library answers every emission with an outcome, so
//! it cannot yet send an `Unobserved` in its place (Design Nexus proposes
//! that `emit` return `Result<Outcome, Unobserved>`). Until it can, an
//! emission with no outcome ends its exchange unanswered: the translator's
//! connection thread stops with the reason on its standard error, and the
//! Nexus reads `Unobserved.Unanswered`.

use crate::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Emitted, Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, SendKeys_Data, Starting_Data, WorkspaceCreate_Data,
};
use crate::signal::{Harness, Herdr, Key, Known, Label, Model, Pane, PaneId, Session};
use crate::EVERY_MODEL;
use datom_codec::Datomizable;
use harness::Launch;
use nexus::{Rejection, Unobserved};
use protos::{Protosizable, Textualizable};
use serde::Deserialize;
use std::process::Stdio;
use translator_contract::Emittable;

/// The source herdr is told its pane's metadata comes from.
const METADATA_SOURCE: &str = "capsule";

/// The longest an agent's name may be: herdr's own limit.
const AGENT_NAME_LENGTH: usize = 32;

/// What a call is made of: the herdr program, the session it is for and the
/// arguments after the session.
struct Call<'a> {
    program: &'a Herdr,
    session: &'a Session,
    arguments: Vec<String>,
}

/// How a herdr call that did not exit `0` ended: herdr's refusal, its exit
/// status, or no outcome at all.
enum Ending {
    Exited(i64),
    Unobserved(Unobserved),
}

impl Call<'_> {
    /// Runs herdr and waits for it; its standard output when it exits zero.
    fn run(&self) -> Result<Vec<u8>, Ending> {
        let output = std::process::Command::new(&self.program.0)
            .arg("--session")
            .arg(&self.session.0)
            .args(&self.arguments)
            .stdin(Stdio::null())
            .output()
            .map_err(|_| Ending::Unobserved(Unobserved::Rejected(Rejection::Unadmitted)))?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(match output.status.code() {
            Some(code) => Ending::Exited(i64::from(code)),
            None => Ending::Unobserved(Unobserved::Unanswered),
        })
    }

    /// Runs herdr for a verb whose outcome carries nothing: exit `0` is its
    /// outcome, and its reply is not read.
    fn done(&self) -> Result<(), Ending> {
        self.run().map(|_| ())
    }
}

/// The outcome of a call that herdr may have refused: its own, its `Un…`
/// with herdr's exit status, or none.
fn ended<Outcome>(
    ending: Result<Outcome, Ending>,
    refused: impl FnOnce(i64) -> Outcome,
) -> Result<Outcome, Unobserved> {
    match ending {
        Ok(outcome) => Ok(outcome),
        Err(Ending::Exited(status)) => Ok(refused(status)),
        Err(Ending::Unobserved(unobserved)) => Err(unobserved),
    }
}

/// The outcome the library can carry today: an emission with no outcome
/// ends its exchange unanswered (see the module's account).
fn carried<Outcome>(observed: Result<Outcome, Unobserved>) -> Outcome {
    match observed {
        Ok(outcome) => outcome,
        Err(unobserved) => panic!("herdr gave this emission no outcome: {unobserved:?}"),
    }
}

fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

impl Harness {
    /// herdr's name for the kind of agent.
    fn kind(&self) -> &'static str {
        match self {
            Harness::Claude => "claude",
            Harness::Codex => "codex",
        }
    }

    fn of_kind(kind: &str) -> Option<Self> {
        match kind {
            "claude" => Some(Harness::Claude),
            "codex" => Some(Harness::Codex),
            _ => None,
        }
    }
}

impl Key {
    /// herdr's name for the key.
    fn name(&self) -> &'static str {
        match self {
            Key::Escape => "esc",
            Key::Enter => "enter",
            Key::Tab => "tab",
            Key::Up => "up",
            Key::Down => "down",
            Key::ControlC => "ctrl+c",
        }
    }
}

impl Model {
    /// The lowercase word the model is written as in an agent's name. The
    /// words are written here and nowhere else; [`Model::of_word`] reads one
    /// back through this.
    fn word(&self) -> &'static str {
        match self {
            Model::Fable => "fable",
            Model::Opus => "opus",
            Model::Sonnet => "sonnet",
            Model::Haiku => "haiku",
            Model::Astra => "astra",
            Model::Sol => "sol",
            Model::Luna => "luna",
            Model::Terra => "terra",
        }
    }

    fn of_word(word: &str) -> Option<Self> {
        EVERY_MODEL
            .iter()
            .find(|model| model.word() == word)
            .cloned()
    }
}

/// The name an agent is started under: its kind, a dash, its model's word,
/// a dash, and its pane's id lowercased with every character outside
/// `[a-z0-9_-]` made a dash, cut to herdr's limit.
fn agent_name(harness: &Harness, model: &Model, pane: &Pane) -> String {
    let identity: String = pane
        .pane_id
        .0
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '-'
            {
                character
            } else {
                '-'
            }
        })
        .collect();
    format!("{}-{}-{identity}", harness.kind(), model.word())
        .chars()
        .take(AGENT_NAME_LENGTH)
        .collect()
}

/// The model an agent's name carries, when it is the shape the Capsule gives
/// it, `<kind>-<model>-…` with the kind of the agent; `None` for an agent
/// started outside the Capsule.
fn model_of_name(harness: &Harness, name: &str) -> Option<Model> {
    let rest = name.strip_prefix(harness.kind())?.strip_prefix('-')?;
    let (word, _pane) = rest.split_once('-')?;
    Model::of_word(word)
}

/// The words a Launch adds to the harness's own command line, after the
/// model: what each harness takes to begin or resume a session.
fn launch_words(harness: &Harness, launch: &Launch) -> Vec<String> {
    match (harness, launch) {
        (Harness::Claude, Launch::Begin(session)) => {
            vec!["--session-id".to_owned(), session.0.clone()]
        }
        (Harness::Claude, Launch::Resume(session)) => {
            vec!["--resume".to_owned(), session.0.clone()]
        }
        (Harness::Codex, Launch::Resume(session)) => {
            vec!["resume".to_owned(), session.0.clone()]
        }
        // Codex takes no id to begin a session: it makes its own.
        (Harness::Codex, Launch::Begin(_)) => Vec::new(),
    }
}

/// What herdr answers a call with: its result.
#[derive(Deserialize)]
struct HerdrReply<Result> {
    result: Result,
}

/// herdr's answer to `workspace create`.
#[derive(Deserialize)]
struct HerdrWorkspace {
    #[serde(rename = "type")]
    kind: String,
    root_pane: HerdrPane,
}

#[derive(Deserialize)]
struct HerdrPane {
    pane_id: String,
}

impl HerdrWorkspace {
    const KIND: &'static str = "workspace_created";

    fn read(bytes: &[u8]) -> Result<Self, Ending> {
        serde_json::from_slice::<HerdrReply<Self>>(bytes)
            .ok()
            .filter(|reply| reply.result.kind == Self::KIND)
            .map(|reply| reply.result)
            .ok_or(Ending::Unobserved(Unobserved::Unanswered))
    }

    fn root_pane(self, session: &Session) -> Pane {
        Pane {
            session: session.clone(),
            pane_id: PaneId(self.root_pane.pane_id),
        }
    }
}

/// herdr's answer to `agent list`.
#[derive(Deserialize)]
struct HerdrAgents {
    #[serde(rename = "type")]
    kind: String,
    agents: Vec<HerdrAgent>,
}

#[derive(Deserialize)]
struct HerdrAgent {
    name: Option<String>,
    agent: Option<String>,
    pane_id: String,
    display_agent: Option<String>,
}

impl HerdrAgents {
    const KIND: &'static str = "agent_list";

    fn read(bytes: &[u8]) -> Result<Self, Ending> {
        serde_json::from_slice::<HerdrReply<Self>>(bytes)
            .ok()
            .filter(|reply| reply.result.kind == Self::KIND)
            .map(|reply| reply.result)
            .ok_or(Ending::Unobserved(Unobserved::Unanswered))
    }

    /// Each agent that runs a harness the Nexus knows, as the pane it is in;
    /// its model is the one its name carries, when the Capsule named it.
    fn into_known(self, session: &Session) -> Vec<Known> {
        self.agents
            .into_iter()
            .filter_map(|agent| {
                let harness = Harness::of_kind(agent.agent.as_deref()?)?;
                let model_option = agent
                    .name
                    .as_deref()
                    .and_then(|name| model_of_name(&harness, name));
                Some(Known {
                    pane: Pane {
                        session: session.clone(),
                        pane_id: PaneId(agent.pane_id),
                    },
                    harness,
                    label_option: agent
                        .display_agent
                        .filter(|label| !label.is_empty())
                        .map(Label),
                    model_option,
                })
            })
            .collect()
    }
}

impl Emittable for WorkspaceCreate_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Creating_Data {
        let call = Call {
            program: &self.herdr,
            session: &self.session,
            arguments: arguments(&[
                "workspace",
                "create",
                "--cwd",
                &self.directory.0,
                "--label",
                &self.label.0,
                "--no-focus",
            ]),
        };
        let created = call
            .run()
            .and_then(|reply| HerdrWorkspace::read(&reply))
            .map(|workspace| Creating_Data::Created(workspace.root_pane(&self.session)));
        carried(ended(created, Creating_Data::Uncreated))
    }
}

impl Emittable for PaneReport_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Reporting_Data {
        let call = Call {
            program: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&[
                "pane",
                "report-metadata",
                &self.pane.pane_id.0,
                "--source",
                METADATA_SOURCE,
                "--display-agent",
                &self.label.0,
            ]),
        };
        carried(ended(
            call.done().map(|()| Reporting_Data::Reported),
            Reporting_Data::Unreported,
        ))
    }
}

impl Emittable for AgentStart_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Starting_Data {
        let name = agent_name(&self.harness, &self.model, &self.pane);
        let mut words = arguments(&[
            "agent",
            "start",
            &name,
            "--kind",
            self.harness.kind(),
            "--pane",
            &self.pane.pane_id.0,
            "--",
            "--model",
            &self.model_id.0,
        ]);
        if let Some(launch) = &self.launch_option {
            words.extend(launch_words(&self.harness, launch));
        }
        let call = Call {
            program: &self.herdr,
            session: &self.pane.session,
            arguments: words,
        };
        carried(ended(
            call.done().map(|()| Starting_Data::Started),
            Starting_Data::Unstarted,
        ))
    }
}

impl Emittable for AgentPrompt_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Prompting_Data {
        let message = self.message.datomize(Vec::new()).protosize().textualize();
        let call = Call {
            program: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&["agent", "prompt", &self.pane.pane_id.0, &message]),
        };
        carried(ended(
            call.done().map(|()| Prompting_Data::Prompted),
            Prompting_Data::Unprompted,
        ))
    }
}

impl Emittable for SendKeys_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Pressing_Data {
        let mut words = arguments(&["pane", "send-keys", &self.pane.pane_id.0]);
        words.extend(self.key_vector.iter().map(|key| key.name().to_owned()));
        let call = Call {
            program: &self.herdr,
            session: &self.pane.session,
            arguments: words,
        };
        carried(ended(
            call.done().map(|()| Pressing_Data::Pressed),
            Pressing_Data::Unpressed,
        ))
    }
}

impl Emittable for PaneClose_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Closing_Data {
        let call = Call {
            program: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&["pane", "close", &self.pane.pane_id.0]),
        };
        carried(ended(
            call.done().map(|()| Closing_Data::Closed),
            Closing_Data::Unclosed,
        ))
    }
}

impl Emittable for AgentList_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Listing_Data {
        let call = Call {
            program: &self.herdr,
            session: &self.session,
            arguments: arguments(&["agent", "list"]),
        };
        let listed = call
            .run()
            .and_then(|reply| HerdrAgents::read(&reply))
            .map(|agents| Listing_Data::Listed(agents.into_known(&self.session)));
        carried(ended(listed, Listing_Data::Unlisted))
    }
}

/// Ethos Zero generates the carrier and its outcomes, not the dispatch.
impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Outcome {
        match self {
            Emission::WorkspaceCreate(emission) => Outcome::Creating(emission.emit()),
            Emission::PaneReport(emission) => Outcome::Reporting(emission.emit()),
            Emission::AgentStart(emission) => Outcome::Starting(emission.emit()),
            Emission::AgentPrompt(emission) => Outcome::Prompting(emission.emit()),
            Emission::SendKeys(emission) => Outcome::Pressing(emission.emit()),
            Emission::PaneClose(emission) => Outcome::Closing(emission.emit()),
            Emission::AgentList(emission) => Outcome::Listing(emission.emit()),
        }
    }
}
