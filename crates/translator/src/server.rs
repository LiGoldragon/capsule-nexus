//! The Capsule Nexus translator: stateless forwarding and Herdr execution.

use crate::generated::argument::{Arguable, ListArgument, PaneCloseArgument};
use crate::runner::{self, Captured};
use capsule_nexus_wire::CapsuleNexus;
#[cfg(feature = "text")]
use capsule_nexus_wire::{meta_call, meta_payload, public_call, public_payload};
use emission_capsule_nexus::{
    AgentListing, AgentPrompt_Data, AgentStart_Data, Emission, Emittable, Execution,
    ExternalOutcome, HerdrCall, Keys_Data, Outcome, PaneListing, TabId, TerminalId, Verb,
    WorkspaceCreate_Data, WorkspaceId, WorkspaceLabel, WorkspaceListing,
};
use serde::Deserialize;
#[cfg(feature = "text")]
use shared_translator::Caller;
use signal_capsule_nexus::{
    AgentKind, ErrorCode, Executable, ExitStatus, Message, Pane, PaneId, Refusal, Session, State,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};
use translator_serving::{EmissionAnswering, Translator};
#[cfg(feature = "text")]
use translator_serving::{MetaTranslating, NexusFailure, PublicTranslating};

/// The Capsule translator keeps no settings.
pub struct CapsuleTranslator;

impl Translator for CapsuleTranslator {
    type Component = CapsuleNexus;
}

#[cfg(feature = "text")]
impl PublicTranslating for CapsuleTranslator {
    type PublicInput = signal_capsule_nexus::Input;
    type PublicOutput = signal_capsule_nexus::Output;
    type PublicCall = public_call::Input;
    type PublicResponse = public_call::Output;
    fn public_call(caller: Caller, input: Self::PublicInput) -> Self::PublicCall {
        public_call::Input::Call(public_call::Call_Data {
            caller,
            public_input: public_payload::Input(input),
        })
    }
    fn public_answered(response: Self::PublicResponse) -> Result<Self::PublicOutput, NexusFailure> {
        match response {
            public_call::Output::Answered(output) => Ok(output.0),
            public_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

#[cfg(feature = "text")]
impl MetaTranslating for CapsuleTranslator {
    type MetaInput = meta_signal_capsule_nexus::Input;
    type MetaOutput = meta_signal_capsule_nexus::Output;
    type MetaCall = meta_call::Input;
    type MetaResponse = meta_call::Output;
    fn meta_call(caller: Caller, input: Self::MetaInput) -> Self::MetaCall {
        let meta_signal_capsule_nexus::Input::Configure(setting) = input;
        meta_call::Input::Call(meta_call::Call_Data {
            caller,
            meta_input: meta_payload::Input(core_meta_capsule_nexus::Input::Configure(setting)),
        })
    }
    fn meta_answered(response: Self::MetaResponse) -> Result<Self::MetaOutput, NexusFailure> {
        match response {
            meta_call::Output::Answered(output) => Ok(match output.0 {
                core_meta_capsule_nexus::Output::Configured(configured) => {
                    meta_signal_capsule_nexus::Output::Configured(
                        meta_signal_capsule_nexus::Configured_Data {
                            set: configured.set,
                            keeper: configured.keeper,
                            readiness: configured.readiness,
                        },
                    )
                }
                core_meta_capsule_nexus::Output::ConfigureRefused(refusal) => {
                    meta_signal_capsule_nexus::Output::ConfigureRefused(refusal)
                }
            }),
            meta_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

impl EmissionAnswering for CapsuleTranslator {
    type Emission = Emission;
    type Outcome = Outcome;
    fn emitted(&self, emission: Self::Emission) -> Self::Outcome {
        let Emission::HerdrCall(call) = emission;
        Outcome::ExternalOutcome(call.emit(self))
    }
}

impl Emittable<CapsuleTranslator> for HerdrCall {
    fn emit(&self, _translator: &CapsuleTranslator) -> ExternalOutcome {
        match &self.herdr.verb {
            Verb::WorkspaceCreate(command) => {
                execute_command(&self.execution, &self.herdr.session, command)
            }
            Verb::WorkspaceList => execute_command(
                &self.execution,
                &self.herdr.session,
                &ListArgument::Workspace,
            ),
            Verb::AgentStart(command) => {
                execute_command(&self.execution, &self.herdr.session, command)
            }
            Verb::AgentPrompt(command) => {
                execute_command(&self.execution, &self.herdr.session, command)
            }
            Verb::Keys(command) => execute_command(&self.execution, &self.herdr.session, command),
            Verb::PaneClose(pane_id) => execute_command(
                &self.execution,
                &self.herdr.session,
                &PaneCloseArgument(pane_id.clone()),
            ),
            Verb::PaneList => {
                execute_command(&self.execution, &self.herdr.session, &ListArgument::Pane)
            }
            Verb::AgentList => {
                execute_command(&self.execution, &self.herdr.session, &ListArgument::Agent)
            }
        }
    }
}

impl Arguable for WorkspaceCreate_Data {
    fn arguments(&self) -> Vec<String> {
        let mut arguments = vec![
            "workspace".into(),
            "create".into(),
            "--cwd".into(),
            self.root.0.clone(),
            "--label".into(),
            emission_capsule_nexus::managed_workspace_label(&self.creation_id).0,
        ];
        for variable in &self.variable_vector {
            arguments.push("--env".into());
            arguments.push(format!("{}={}", variable.name.0, variable.value.0));
        }
        arguments
    }
}

impl Arguable for AgentStart_Data {
    fn arguments(&self) -> Vec<String> {
        let mut arguments = vec![
            "agent".into(),
            "start".into(),
            self.command.agent_name.0.clone(),
            "--kind".into(),
            agent_kind(&self.command.agent_kind).into(),
            "--pane".into(),
            self.pane_id.0.clone(),
        ];
        if let Executable::Explicit(program) = &self.command.executable {
            arguments.push("--executable".into());
            arguments.push(program.0.clone());
        }
        arguments.push("--timeout".into());
        arguments.push(self.timeout.0.to_string());
        if !self.command.string_vector.is_empty() {
            arguments.push("--".into());
            arguments.extend(self.command.string_vector.iter().cloned());
        }
        arguments
    }
}

impl Arguable for AgentPrompt_Data {
    fn arguments(&self) -> Vec<String> {
        vec![
            "agent".into(),
            "prompt".into(),
            self.pane_id.0.clone(),
            self.text.0.clone(),
        ]
    }
}

impl Arguable for Keys_Data {
    fn arguments(&self) -> Vec<String> {
        let mut arguments = vec![
            "pane".into(),
            "send-keys".into(),
            self.pane_id.0.clone(),
        ];
        arguments.extend(self.keys.0.iter().cloned());
        arguments
    }
}

impl Arguable for PaneCloseArgument {
    fn arguments(&self) -> Vec<String> {
        vec![
            "pane".into(),
            "close".into(),
            self.0.0.clone(),
        ]
    }
}

impl Arguable for ListArgument {
    fn arguments(&self) -> Vec<String> {
        let collection = match self {
            Self::Workspace => "workspace",
            Self::Pane => "pane",
            Self::Agent => "agent",
        };
        vec![collection.into(), "list".into()]
    }
}

trait ExternalCommand: Arguable {
    fn response_id(&self) -> &'static str;
    fn decode_success(&self, stdout: &[u8], session: &Session) -> ExternalOutcome;
}

fn execute_command<T: ExternalCommand>(execution: &Execution, session: &Session, command: &T) -> ExternalOutcome {
    let Ok(milliseconds) = u64::try_from(execution.timeout.0) else { return ExternalOutcome::Uncertain };
    let Ok(output_limit) = usize::try_from(execution.output_limit.0) else { return ExternalOutcome::Uncertain };
    if milliseconds == 0 || output_limit == 0 {
        return ExternalOutcome::Uncertain;
    }
    let Some(deadline) = Instant::now().checked_add(Duration::from_millis(milliseconds)) else {
        return ExternalOutcome::Uncertain;
    };
    let mut arguments = vec![OsString::from("--session"), OsString::from(&session.0)];
    arguments.extend(command.arguments().into_iter().map(OsString::from));
    let captured = match runner::run(Path::new(&execution.program.0), &arguments, deadline, output_limit) {
        Ok(captured) => captured,
        Err(error) => {
            eprintln!("herdr client execution failed: {error}");
            return ExternalOutcome::Uncertain;
        }
    };
    if !captured.status.success() {
        return refusal_or_uncertain(&captured, command.response_id());
    }
    command.decode_success(&captured.stdout, session)
}

impl ExternalCommand for WorkspaceCreate_Data {
    fn response_id(&self) -> &'static str { "cli:workspace:create" }
    fn decode_success(&self, stdout: &[u8], session: &Session) -> ExternalOutcome {
        decode_workspace(stdout, session)
    }
}

impl ExternalCommand for AgentStart_Data {
    fn response_id(&self) -> &'static str { "cli:agent:start" }
    fn decode_success(&self, stdout: &[u8], _session: &Session) -> ExternalOutcome {
        decode_start(
            stdout,
            &self.pane_id.0,
            &self.command.agent_name.0,
            agent_kind(&self.command.agent_kind),
        )
    }
}

impl ExternalCommand for AgentPrompt_Data {
    fn response_id(&self) -> &'static str { "cli:agent:prompt" }
    fn decode_success(&self, stdout: &[u8], _session: &Session) -> ExternalOutcome {
        decode_prompt(stdout, &self.pane_id.0)
    }
}

impl ExternalCommand for Keys_Data {
    fn response_id(&self) -> &'static str { "cli:pane:send-keys" }
    fn decode_success(&self, stdout: &[u8], _session: &Session) -> ExternalOutcome {
        if stdout.is_empty() { ExternalOutcome::Done } else { ExternalOutcome::Uncertain }
    }
}

impl ExternalCommand for PaneCloseArgument {
    fn response_id(&self) -> &'static str { "cli:pane:close" }
    fn decode_success(&self, stdout: &[u8], _session: &Session) -> ExternalOutcome {
        decode_ok(stdout, Some(self.response_id()))
    }
}

impl ExternalCommand for ListArgument {
    fn response_id(&self) -> &'static str {
        match self {
            Self::Workspace => "cli:workspace:list",
            Self::Pane => "cli:pane:list",
            Self::Agent => "cli:agent:list",
        }
    }
    fn decode_success(&self, stdout: &[u8], session: &Session) -> ExternalOutcome {
        match self {
            Self::Workspace => decode_workspaces(stdout),
            Self::Pane => decode_panes(stdout, session),
            Self::Agent => decode_agents(stdout, session),
        }
    }
}

fn refusal_or_uncertain(captured: &Captured, expected_id: &str) -> ExternalOutcome {
    // Herdr's failure contract is one JSON envelope on stderr. Stdout is the
    // success channel and is never tried as a fallback failure language.
    let envelope = serde_json::from_slice::<ErrorEnvelope>(&captured.stderr);
    let Ok(envelope) = envelope else {
        eprintln!(
            "herdr refusal was not its stderr JSON contract (status={:?}, stdout_bytes={}, stderr_bytes={})",
            captured.status.code(),
            captured.stdout.len(),
            captured.stderr.len(),
        );
        return ExternalOutcome::Uncertain;
    };
    if envelope.id != expected_id {
        return ExternalOutcome::Uncertain;
    }
    ExternalOutcome::Refused(Refusal {
        error_code: ErrorCode(envelope.error.code),
        exit_status_option: captured
            .status
            .code()
            .map(|code| ExitStatus(i64::from(code))),
        message: Message(envelope.error.message),
    })
}

#[derive(Deserialize)]
struct Envelope<T> {
    id: String,
    result: T,
}

#[derive(Deserialize)]
struct ErrorEnvelope {
    #[allow(dead_code)]
    id: String,
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    code: String,
    message: String,
}

#[derive(Clone, Deserialize)]
struct PaneJson {
    pane_id: String,
    terminal_id: String,
    workspace_id: String,
    tab_id: String,
    #[allow(dead_code)]
    focused: bool,
    #[allow(dead_code)]
    agent_status: AgentStatus,
    #[allow(dead_code)]
    revision: u64,
}

#[derive(Clone, Deserialize)]
struct AgentJson {
    terminal_id: String,
    name: Option<String>,
    agent: Option<String>,
    agent_status: AgentStatus,
    workspace_id: String,
    tab_id: String,
    pane_id: String,
    #[allow(dead_code)]
    focused: bool,
    #[serde(default)]
    interactive_ready: bool,
    #[allow(dead_code)]
    revision: u64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum AgentStatus {
    Idle,
    Working,
    Blocked,
    Done,
    Unknown,
}

#[derive(Deserialize)]
struct WorkspaceResult {
    #[serde(rename = "type")]
    kind: String,
    #[allow(dead_code)]
    workspace: serde_json::Value,
    #[allow(dead_code)]
    tab: serde_json::Value,
    root_pane: PaneJson,
}

#[derive(Deserialize)]
struct WorkspaceListResult {
    #[serde(rename = "type")]
    kind: String,
    workspaces: Vec<WorkspaceListItem>,
}

#[derive(Deserialize)]
struct WorkspaceListItem {
    workspace_id: String,
    label: String,
}

#[derive(Deserialize)]
struct StartResult {
    #[serde(rename = "type")]
    kind: String,
    agent: AgentJson,
    #[allow(dead_code)]
    argv: Vec<String>,
    #[serde(default)]
    #[allow(dead_code)]
    executable: Option<String>,
}

#[derive(Deserialize)]
struct PromptResult {
    #[serde(rename = "type")]
    kind: String,
    agent: AgentJson,
}

#[derive(Deserialize)]
struct OkResult {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct PaneListResult {
    #[serde(rename = "type")]
    kind: String,
    panes: Vec<PaneJson>,
}

#[derive(Deserialize)]
struct AgentListResult {
    #[serde(rename = "type")]
    kind: String,
    agents: Vec<AgentJson>,
}

fn decode_workspace(bytes: &[u8], session: &Session) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<WorkspaceResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.id != "cli:workspace:create" || envelope.result.kind != "workspace_created" {
        return ExternalOutcome::Uncertain;
    }
    ExternalOutcome::Created(Pane {
        session: session.clone(),
        pane_id: PaneId(envelope.result.root_pane.pane_id),
    })
}

fn decode_workspaces(bytes: &[u8]) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<WorkspaceListResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.id != "cli:workspace:list" || envelope.result.kind != "workspace_list" {
        return ExternalOutcome::Uncertain;
    }
    let mut workspace_ids = HashSet::new();
    let mut listings = Vec::with_capacity(envelope.result.workspaces.len());
    for workspace in envelope.result.workspaces {
        if !workspace_ids.insert(workspace.workspace_id.clone()) {
            return ExternalOutcome::Uncertain;
        }
        listings.push(WorkspaceListing {
            workspace_id: WorkspaceId(workspace.workspace_id),
            workspace_label: WorkspaceLabel(workspace.label),
        });
    }
    ExternalOutcome::Workspaces(listings)
}

fn decode_start(bytes: &[u8], pane_id: &str, name: &str, kind: &str) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<StartResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    let result = envelope.result;
    if envelope.id != "cli:agent:start"
        || result.kind != "agent_started"
        || result.agent.pane_id != pane_id
        || result.agent.name.as_deref() != Some(name)
        || result.agent.agent.as_deref() != Some(kind)
        || !result.agent.interactive_ready
    {
        return ExternalOutcome::Uncertain;
    }
    ExternalOutcome::Started(agent_state(&result.agent))
}

fn decode_prompt(bytes: &[u8], pane_id: &str) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<PromptResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.id == "cli:agent:prompt"
        && envelope.result.kind == "agent_prompted"
        && envelope.result.agent.pane_id == pane_id
    {
        ExternalOutcome::Done
    } else {
        ExternalOutcome::Uncertain
    }
}

fn decode_ok(bytes: &[u8], expected_id: Option<&str>) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<OkResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.result.kind == "ok" && expected_id.is_none_or(|expected| envelope.id == expected) {
        ExternalOutcome::Done
    } else {
        ExternalOutcome::Uncertain
    }
}

fn decode_panes(bytes: &[u8], session: &Session) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<PaneListResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.id != "cli:pane:list" || envelope.result.kind != "pane_list" {
        return ExternalOutcome::Uncertain;
    }
    let mut pane_ids = HashSet::new();
    for pane in &envelope.result.panes {
        if !pane_ids.insert(pane.pane_id.as_str()) {
            return ExternalOutcome::Uncertain;
        }
    }
    ExternalOutcome::Panes(
        envelope
            .result
            .panes
            .into_iter()
            .map(|pane| PaneListing {
                pane: Pane {
                    session: session.clone(),
                    pane_id: PaneId(pane.pane_id),
                },
                terminal_id: TerminalId(pane.terminal_id),
                workspace_id: WorkspaceId(pane.workspace_id),
                tab_id: TabId(pane.tab_id),
            })
            .collect(),
    )
}

fn decode_agents(bytes: &[u8], session: &Session) -> ExternalOutcome {
    let Ok(envelope) = serde_json::from_slice::<Envelope<AgentListResult>>(bytes) else {
        return ExternalOutcome::Uncertain;
    };
    if envelope.id != "cli:agent:list" || envelope.result.kind != "agent_list" {
        return ExternalOutcome::Uncertain;
    }
    let mut pane_ids = HashSet::new();
    let mut listings = Vec::with_capacity(envelope.result.agents.len());
    for agent in envelope.result.agents {
        if !pane_ids.insert(agent.pane_id.clone()) {
            return ExternalOutcome::Uncertain;
        }
        let state = agent_state(&agent);
        listings.push(AgentListing {
            pane: Pane {
                session: session.clone(),
                pane_id: PaneId(agent.pane_id),
            },
            terminal_id: TerminalId(agent.terminal_id),
            workspace_id: WorkspaceId(agent.workspace_id),
            tab_id: TabId(agent.tab_id),
            state,
        });
    }
    ExternalOutcome::Agents(listings)
}

fn agent_state(agent: &AgentJson) -> State {
    match agent.agent_status {
        AgentStatus::Working | AgentStatus::Blocked => State::Busy,
        AgentStatus::Idle | AgentStatus::Done if agent.interactive_ready => State::Idle,
        AgentStatus::Idle | AgentStatus::Done | AgentStatus::Unknown => State::Open,
    }
}

fn agent_kind(kind: &AgentKind) -> &'static str {
    match kind {
        AgentKind::Pi => "pi",
        AgentKind::Claude => "claude",
        AgentKind::Codex => "codex",
        AgentKind::Gemini => "gemini",
        AgentKind::Cursor => "cursor",
        AgentKind::Devin => "devin",
        AgentKind::Agy => "agy",
        AgentKind::Cline => "cline",
        AgentKind::Omp => "omp",
        AgentKind::Mastracode => "mastracode",
        AgentKind::Opencode => "opencode",
        AgentKind::Copilot => "copilot",
        AgentKind::Kimi => "kimi",
        AgentKind::Kiro => "kiro",
        AgentKind::Droid => "droid",
        AgentKind::Amp => "amp",
        AgentKind::Grok => "grok",
        AgentKind::Hermes => "hermes",
        AgentKind::Kilo => "kilo",
        AgentKind::Qodercli => "qodercli",
        AgentKind::Qwen => "qwen",
        AgentKind::Maki => "maki",
    }
}


#[cfg(all(test, feature = "text"))]
mod tests {
    const MAXIMUM_SIGNAL_BYTES: usize = signal::MAXIMUM_SIGNAL_BYTES;
    use super::*;
    use shared_translator::placement::Place;
    use std::collections::HashMap;
    use std::os::unix::net::UnixStream;
    use translator_serving::{Connection, ConnectionServing, Endpoint, ValidTextBudget};

    fn place(runtime: &str) -> Place {
        Place {
            place_name: shared_translator::placement::PlaceName("test".into()),
            runtime: shared_translator::placement::Runtime(runtime.into()),
            state: shared_translator::placement::State(runtime.into()),
        }
    }

    fn admission() -> nexus_exchange::ValidAdmission {
        nexus_exchange::ValidAdmission {
            deadline: Duration::from_secs(1),
            frame_capacity: MAXIMUM_SIGNAL_BYTES,
            retry_delay: Duration::from_millis(5),
        }
    }

    /// Serves one request, unpaired, as the translator socket `endpoint`.
    fn serve(
        stream: &mut UnixStream,
        translator: &CapsuleTranslator,
        place: &Place,
        endpoint: Endpoint,
    ) {
        Connection {
            translator,
            place,
            endpoint,
            admission: admission(),
            budget: ValidTextBudget::MAXIMUM,
        }
        .serve(stream)
        .expect("isolated request served");
    }

    fn meta_request(translator: &CapsuleTranslator, text: &str) -> crate::transport::Frame {
        use crate::transport::{Frame, LaneReading, LaneWriting};
        use crate::transport::{Kind, Lane};
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        LaneWriting::write_lane_frame(
            &mut client,
            &Frame {
                lane: Lane::MetaText,
                kind: Kind::Request,
                payload: text.as_bytes().to_vec(),
            },
            MAXIMUM_SIGNAL_BYTES,
        )
        .expect("request frame");
        serve(&mut server, translator, &place("/tmp"), Endpoint::Meta);
        LaneReading::read_lane_frame(&mut client, MAXIMUM_SIGNAL_BYTES).expect("response frame")
    }

    #[test]
    fn meta_lane_is_rejected_on_the_public_endpoint() {
        use crate::transport::{Frame, LaneReading, LaneWriting};
        use crate::transport::{Kind, Lane};
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        LaneWriting::write_lane_frame(
            &mut client,
            &Frame {
                lane: Lane::MetaText,
                kind: Kind::Request,
                payload: b"Configure.HerdrPath./bin/true".to_vec(),
            },
            MAXIMUM_SIGNAL_BYTES,
        )
        .expect("request frame");
        serve(
            &mut server,
            &CapsuleTranslator,
            &place("/tmp"),
            Endpoint::Public,
        );
        assert_eq!(
            LaneReading::read_lane_frame(&mut client, MAXIMUM_SIGNAL_BYTES)
                .expect("response")
                .kind,
            Kind::Failed
        );
    }

    #[test]
    fn malformed_meta_text_fails_only_its_exchange() {
        assert_eq!(meta_request(&CapsuleTranslator, "Configure.").kind, crate::transport::Kind::Failed);
    }

    fn pane(id: &str, status: &str) -> String {
        format!(
            r#"{{"pane_id":"{id}","terminal_id":"t-{id}","workspace_id":"w","tab_id":"tab","focused":false,"agent_status":"{status}","revision":1}}"#
        )
    }

    fn agent(id: &str, status: &str, ready: bool) -> String {
        format!(
            r#"{{"pane_id":"{id}","terminal_id":"t-{id}","workspace_id":"w","tab_id":"tab","focused":false,"agent_status":"{status}","interactive_ready":{ready},"revision":1}}"#
        )
    }

    #[test]
    fn separate_list_decoders_preserve_readiness_and_identity() {
        let panes = format!(
            r#"{{"id":"cli:pane:list","result":{{"type":"pane_list","panes":[{},{},{}]}}}}"#,
            pane("idle", "idle"),
            pane("blocked", "blocked"),
            pane("plain", "unknown")
        );
        let agents = format!(
            r#"{{"id":"cli:agent:list","result":{{"type":"agent_list","agents":[{},{}]}}}}"#,
            agent("idle", "idle", true),
            agent("blocked", "blocked", false)
        );
        let ExternalOutcome::Panes(panes) = decode_panes(panes.as_bytes(), &Session("main".into()))
        else {
            panic!("pane listing expected");
        };
        assert_eq!(panes.len(), 3);
        let ExternalOutcome::Agents(agents) = decode_agents(agents.as_bytes(), &Session("main".into()))
        else {
            panic!("agent listing expected");
        };
        let states: HashMap<_, _> = agents
            .into_iter()
            .map(|item| (item.pane.pane_id.0, item.state))
            .collect();
        assert_eq!(states["idle"], State::Idle);
        assert_eq!(states["blocked"], State::Busy);
    }

    #[test]
    fn duplicate_entries_are_uncertain_within_each_external_result() {
        let one = pane("p", "unknown");
        let duplicate = format!(
            r#"{{"id":"cli:pane:list","result":{{"type":"pane_list","panes":[{one},{one}]}}}}"#
        );
        assert!(matches!(
            decode_panes(duplicate.as_bytes(), &Session("main".into())),
            ExternalOutcome::Uncertain
        ));

        let duplicate_agent = agent("other", "idle", true);
        let agents = format!(
            r#"{{"id":"cli:agent:list","result":{{"type":"agent_list","agents":[{duplicate_agent},{duplicate_agent}]}}}}"#,
        );
        assert!(matches!(
            decode_agents(agents.as_bytes(), &Session("main".into())),
            ExternalOutcome::Uncertain
        ));
    }

    #[test]
    fn unknown_status_is_uncertain() {
        let panes = format!(
            r#"{{"id":"cli:pane:list","result":{{"type":"pane_list","panes":[{}]}}}}"#,
            pane("p", "impossible")
        );
        assert!(matches!(
            decode_panes(panes.as_bytes(), &Session("main".into())),
            ExternalOutcome::Uncertain
        ));
    }

    #[test]
    fn start_accepts_the_minimal_and_convenience_envelopes() {
        let agent = r#"{"terminal_id":"t","name":"probe","agent":"codex","agent_status":"idle","workspace_id":"w","tab_id":"tab","pane_id":"w:p","focused":true,"interactive_ready":true,"revision":2}"#;
        let minimal = format!(
            r#"{{"id":"cli:agent:start","result":{{"type":"agent_started","agent":{agent},"argv":["codex"]}}}}"#
        );
        let convenience = format!(
            r#"{{"id":"cli:agent:start","result":{{"type":"agent_started","agent":{agent},"argv":["codex"],"executable":"codex"}}}}"#
        );
        assert_eq!(
            decode_start(minimal.as_bytes(), "w:p", "probe", "codex"),
            ExternalOutcome::Started(State::Idle)
        );
        assert_eq!(
            decode_start(convenience.as_bytes(), "w:p", "probe", "codex"),
            ExternalOutcome::Started(State::Idle)
        );
    }

}
