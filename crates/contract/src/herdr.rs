//! Every word herdr is called by, and every word it answers with: the
//! translator's alone. An emission is one herdr process call,
//! `<Program> --session <session> <verb…>`, made as a
//! [`translator_contract::ProcessCall`] within the Milliseconds the Herdr
//! configures, and emitted. What herdr answered is read into a type of this
//! module's own, turned into the outcome the Nexus matches on, and dropped.
//!
//! How a herdr call ends:
//! - herdr exits `0`: the emission's own outcome, read from its reply where
//!   the outcome carries something;
//! - herdr exits with a code other than `0`: the emission's `Un…` outcome,
//!   carrying herdr's exit status, and no other number;
//! - herdr cannot be run: no outcome, `Unobserved.Rejected.Unadmitted`, as
//!   nothing was done;
//! - herdr outlasts its Milliseconds and is killed, exits `0` with a reply
//!   that cannot be read, or is ended by a signal: no outcome,
//!   `Unobserved.Unanswered`, as the call may have been made.
//!
//! Each `emit` returns the outcome or the `Unobserved`, and the shared
//! translator serving answers the Nexus with the same.

use crate::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Emitted, Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, SendKeys_Data, Starting_Data, WorkspaceCreate_Data,
};
use crate::signal::{
    Harness, Herdr, Key, Known, Model, Pane, PaneId, QuintupleEffort, Session, SextupleEffort,
};
use datom_codec::Datomizable;
use harness::Launch;
use loom::ThreadName;
use nexus::{Rejection, Unobserved};
use protos::{Compactable, Protosizable};
use serde::Deserialize;
use shared_translator::{decode, encode};
use translator_contract::{
    Argument, Arguments, Emittable, ProcessCall, Program, StandardInput, Timeout,
};
use translator_serving::{Budgeting, ValidTextBudget};

/// The source herdr is told its pane's metadata comes from.
const METADATA_SOURCE: &str = "capsule";

/// The longest an agent's name may be: herdr's own limit.
const AGENT_NAME_LENGTH: usize = 32;

/// What a call is made of: the herdr it is made with, the session it is for
/// and the arguments after the session.
struct Call<'a> {
    herdr: &'a Herdr,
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
    /// The call, as a process call within the herdr's Milliseconds; what
    /// herdr returns is read to signal's own maximum, and a return that
    /// outgrows it is `Unanswered` (vision nexus 1.4.0).
    fn process_call(&self) -> ProcessCall {
        let words = ["--session", self.session.0.as_str()]
            .into_iter()
            .map(str::to_owned)
            .chain(self.arguments.iter().cloned());
        ProcessCall {
            program: Program(self.herdr.program.0.clone()),
            arguments: Arguments(words.map(Argument).collect()),
            standard_input: StandardInput::Null,
            timeout: Timeout(self.herdr.milliseconds.0),
        }
    }

    /// Runs herdr and waits for it, no longer than its Milliseconds; its
    /// standard output when it exits zero.
    fn run(&self) -> Result<Vec<u8>, Ending> {
        let returned = self.process_call().emit().map_err(Ending::Unobserved)?;
        if returned.status.success() {
            return Ok(returned.stdout);
        }
        Err(match returned.status.code() {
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

/// The value written as its datom on one line, as herdr takes a label: the
/// canonical text expands vertically.
fn on_one_line<Value: Datomizable>(value: &Value) -> String {
    value.datomize(Vec::new()).protosize().compact()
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

    /// The words the harness's own command line takes an effort by.
    fn effort_words(&self, effort: &SextupleEffort) -> Vec<String> {
        match self {
            Harness::Claude => vec!["--effort".to_owned(), effort.word().to_owned()],
            Harness::Codex => vec![
                "-c".to_owned(),
                format!("model_reasoning_effort={}", effort.word()),
            ],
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

/// Every effort there is, the sextuple's: the quintuple's are among them.
const EVERY_EFFORT: [SextupleEffort; 6] = [
    SextupleEffort::Low,
    SextupleEffort::Medium,
    SextupleEffort::High,
    SextupleEffort::ExtraHigh,
    SextupleEffort::Max,
    SextupleEffort::Ultra,
];

impl From<&QuintupleEffort> for SextupleEffort {
    fn from(effort: &QuintupleEffort) -> Self {
        match effort {
            QuintupleEffort::Low => SextupleEffort::Low,
            QuintupleEffort::Medium => SextupleEffort::Medium,
            QuintupleEffort::High => SextupleEffort::High,
            QuintupleEffort::ExtraHigh => SextupleEffort::ExtraHigh,
            QuintupleEffort::Max => SextupleEffort::Max,
        }
    }
}

impl SextupleEffort {
    /// The word the harnesses call the effort by, on their command lines and
    /// in an agent's name. The words are written here and nowhere else;
    /// [`SextupleEffort::of_word`] reads one back through this.
    fn word(&self) -> &'static str {
        match self {
            SextupleEffort::Low => "low",
            SextupleEffort::Medium => "medium",
            SextupleEffort::High => "high",
            SextupleEffort::ExtraHigh => "xhigh",
            SextupleEffort::Max => "max",
            SextupleEffort::Ultra => "ultra",
        }
    }

    fn of_word(word: &str) -> Option<Self> {
        EVERY_EFFORT
            .iter()
            .find(|effort| effort.word() == word)
            .cloned()
    }
}

impl Model {
    /// The effort the model carries, as the sextuple's.
    fn effort(&self) -> SextupleEffort {
        match self {
            Model::Fable(effort)
            | Model::Opus(effort)
            | Model::Sonnet(effort)
            | Model::Haiku(effort)
            | Model::Luna(effort) => effort.into(),
            Model::Astra(effort) | Model::Sol(effort) | Model::Terra(effort) => effort.clone(),
        }
    }

    /// The lowercase head of the model's datom: `Fable.ExtraHigh` is
    /// `fable`. No second table of the models is written: the datom codec
    /// knows them.
    fn head(&self) -> String {
        let text = encode(self);
        let head = text.split('.').next().unwrap_or(&text);
        head.to_lowercase()
    }

    /// The model a lowercase head and an effort word name, read back through
    /// the datom codec: `fable` and `xhigh` are `Fable.ExtraHigh`. `None` for
    /// a head no model has, an effort word no effort has, or an effort the
    /// model does not have.
    fn of_words(head: &str, effort_word: &str) -> Option<Self> {
        let effort = SextupleEffort::of_word(effort_word)?;
        let mut characters = head.chars();
        let first = characters.next()?;
        let text = format!(
            "{}{}.{}",
            first.to_uppercase(),
            characters.as_str(),
            encode(&effort)
        );
        decode::<Model>(&text, &mut ValidTextBudget::MAXIMUM.budget()).ok()
    }
}

/// The name an agent is started under: its kind, its model's lowercase head,
/// its effort's word, and its pane's id lowercased with every character
/// outside `[a-z0-9_-]` made a dash, each joined by a dash and cut to herdr's
/// limit.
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
    format!(
        "{}-{}-{}-{identity}",
        harness.kind(),
        model.head(),
        model.effort().word()
    )
    .chars()
    .take(AGENT_NAME_LENGTH)
    .collect()
}

/// The model an agent's name carries, when it is the shape the Capsule gives
/// it, `<kind>-<model>-<effort>-…` with the kind of the agent; `None` for an
/// agent started outside the Capsule.
fn model_of_name(harness: &Harness, name: &str) -> Option<Model> {
    let rest = name.strip_prefix(harness.kind())?.strip_prefix('-')?;
    let (head, rest) = rest.split_once('-')?;
    let (effort_word, _pane) = rest.split_once('-')?;
    Model::of_words(head, effort_word)
}

/// The words a Launch adds to the harness's own command line, after the
/// model and its effort; none for a launch the harness does not take
/// ([`Harness::takes`]). Only Claude takes `Begin`, so its words are Claude's.
fn launch_words(harness: &Harness, launch: &Launch) -> Option<Vec<String>> {
    if !harness.takes(launch) {
        return None;
    }
    Some(match (launch, harness) {
        (Launch::Begin(session), _) => vec!["--session-id".to_owned(), session.0.clone()],
        (Launch::Resume(session), Harness::Claude) => {
            vec!["--resume".to_owned(), session.0.clone()]
        }
        (Launch::Resume(session), Harness::Codex) => vec!["resume".to_owned(), session.0.clone()],
    })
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
    /// its model and effort are the ones its name carries, and its thread's
    /// name the one its label decodes to, when the Capsule named them.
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
                    thread_name_option: agent.display_agent.as_deref().and_then(|label| {
                        decode::<ThreadName>(label, &mut ValidTextBudget::MAXIMUM.budget()).ok()
                    }),
                    model_option,
                })
            })
            .collect()
    }
}

impl Emittable for WorkspaceCreate_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Creating_Data, Unobserved> {
        let call = Call {
            herdr: &self.herdr,
            session: &self.session,
            arguments: arguments(&[
                "workspace",
                "create",
                "--cwd",
                &self.directory.0,
                "--label",
                &on_one_line(&self.thread_name),
                "--no-focus",
            ]),
        };
        let created = call
            .run()
            .and_then(|reply| HerdrWorkspace::read(&reply))
            .map(|workspace| Creating_Data::Created(workspace.root_pane(&self.session)));
        ended(created, Creating_Data::Uncreated)
    }
}

impl Emittable for PaneReport_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Reporting_Data, Unobserved> {
        let call = Call {
            herdr: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&[
                "pane",
                "report-metadata",
                &self.pane.pane_id.0,
                "--source",
                METADATA_SOURCE,
                "--display-agent",
                &on_one_line(&self.thread_name),
            ]),
        };
        ended(
            call.done().map(|()| Reporting_Data::Reported),
            Reporting_Data::Unreported,
        )
    }
}

impl Emittable for AgentStart_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Starting_Data, Unobserved> {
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
        words.extend(self.harness.effort_words(&self.model.effort()));
        if let Some(launch) = &self.launch_option {
            // A launch the harness does not take is refused before the call.
            let launched = launch_words(&self.harness, launch)
                .ok_or(Unobserved::Rejected(Rejection::Unadmitted))?;
            words.extend(launched);
        }
        let call = Call {
            herdr: &self.herdr,
            session: &self.pane.session,
            arguments: words,
        };
        ended(
            call.done().map(|()| Starting_Data::Started),
            Starting_Data::Unstarted,
        )
    }
}

impl Emittable for AgentPrompt_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Prompting_Data, Unobserved> {
        let message = encode(&self.message);
        let call = Call {
            herdr: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&["agent", "prompt", &self.pane.pane_id.0, &message]),
        };
        ended(
            call.done().map(|()| Prompting_Data::Prompted),
            Prompting_Data::Unprompted,
        )
    }
}

impl Emittable for SendKeys_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Pressing_Data, Unobserved> {
        let mut words = arguments(&["pane", "send-keys", &self.pane.pane_id.0]);
        words.extend(self.key_vector.iter().map(|key| key.name().to_owned()));
        let call = Call {
            herdr: &self.herdr,
            session: &self.pane.session,
            arguments: words,
        };
        ended(
            call.done().map(|()| Pressing_Data::Pressed),
            Pressing_Data::Unpressed,
        )
    }
}

impl Emittable for PaneClose_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Closing_Data, Unobserved> {
        let call = Call {
            herdr: &self.herdr,
            session: &self.pane.session,
            arguments: arguments(&["pane", "close", &self.pane.pane_id.0]),
        };
        ended(
            call.done().map(|()| Closing_Data::Closed),
            Closing_Data::Unclosed,
        )
    }
}

impl Emittable for AgentList_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Listing_Data, Unobserved> {
        let call = Call {
            herdr: &self.herdr,
            session: &self.session,
            arguments: arguments(&["agent", "list"]),
        };
        let listed = call
            .run()
            .and_then(|reply| HerdrAgents::read(&reply))
            .map(|agents| Listing_Data::Listed(agents.into_known(&self.session)));
        ended(listed, Listing_Data::Unlisted)
    }
}

/// Ethos Zero generates the carrier and its outcomes, not the dispatch.
impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        match self {
            Emission::WorkspaceCreate(emission) => emission.emit().map(Outcome::Creating),
            Emission::PaneReport(emission) => emission.emit().map(Outcome::Reporting),
            Emission::AgentStart(emission) => emission.emit().map(Outcome::Starting),
            Emission::AgentPrompt(emission) => emission.emit().map(Outcome::Prompting),
            Emission::SendKeys(emission) => emission.emit().map(Outcome::Pressing),
            Emission::PaneClose(emission) => emission.emit().map(Outcome::Closing),
            Emission::AgentList(emission) => emission.emit().map(Outcome::Listing),
        }
    }
}
