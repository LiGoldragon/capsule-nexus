//! The Capsule Nexus: one Matrix behind a mutex, the public and the meta
//! signal answered over it, and every effect an emission its translator
//! carries out. The Nexus makes no string and works on none: it matches on
//! the variants of its contracts. The serving itself is every Nexus's, in
//! `nexus-serving`.

use capsule::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, SendKeys_Data, Starting_Data, WorkspaceCreate_Data,
};
use capsule::matrix::Configuration;
use capsule::meta::Set;
use capsule::signal::{
    Harness, Herdr, Known, ModelId, Output, Pane, Press_Data, Prompt_Data, Session, Start_Data,
};
use capsule::CompleteConfiguration;
use capsule_nexus_wire::configuration::ConfigurationFile;
use capsule_nexus_wire::{public_call, public_payload, CapsuleNexus, ValidAdmission};
use harness::Launch;
use nexus_serving::{
    EmissionLane, Emitting, MetaAnswering, PeerAdmitting, PublicServing, Reply,
    SubscriptionClosing, TransportBounded, Unobserved,
};
use shared_translator::Caller;
use signal::{Frame, FrameCapacity};
use std::convert::Infallible;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The Capsule Nexus's four socket paths in its place.
pub type SocketPaths = nexus_serving::SocketPaths<CapsuleNexus>;

/// One accepted public connection.
pub type AcceptedPublic = nexus_serving::AcceptedPublic<()>;

/// One public connection, served with the Nexus's bodies.
pub type PublicConnection = nexus_serving::PublicConnection<Capsule<TranslatorLane>>;

/// One meta connection, served with the Nexus's bodies.
pub type MetaConnection = nexus_serving::MetaConnection<Capsule<TranslatorLane>>;

/// The bounds the public socket is served within: the admission the pair
/// launcher handed the Nexus.
pub struct Bounds {
    pub admission: ValidAdmission,
}

impl TransportBounded for Bounds {
    fn transport_timeout(&self) -> Duration {
        self.admission.deadline
    }

    fn frame_capacity(&self) -> FrameCapacity {
        FrameCapacity::from(self.admission.frame_capacity)
    }
}

/// What carries an emission to its translator and brings its outcome back,
/// or says that it could not.
pub trait Emitter: Send + Sync + 'static {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved>;
}

/// The lane to the paired translator's public socket, within the admission.
pub struct TranslatorLane {
    lane: EmissionLane,
    admission: ValidAdmission,
}

impl TranslatorLane {
    pub fn new(paths: &SocketPaths, admission: ValidAdmission) -> Self {
        Self {
            lane: EmissionLane::from(paths.translator.clone()),
            admission,
        }
    }
}

impl Emitter for TranslatorLane {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        self.lane.emit::<_, Outcome>(
            &emission,
            self.admission.deadline,
            self.admission.frame_capacity,
        )
    }
}

/// What the Nexus holds: the configuration it was started with, as it has
/// been changed since, and nothing else. Herdr is the master of the panes.
struct Matrix {
    configuration: CompleteConfiguration,
}

struct Held<Carrying> {
    matrix: Mutex<Matrix>,
    emitter: Carrying,
    configuration_file: ConfigurationFile,
    bounds: Arc<Bounds>,
}

/// The Capsule Nexus, shared by the accepting threads and every connection.
pub struct Capsule<Carrying> {
    held: Arc<Held<Carrying>>,
}

impl<Carrying> Clone for Capsule<Carrying> {
    fn clone(&self) -> Self {
        Self {
            held: Arc::clone(&self.held),
        }
    }
}

/// The outcome an emission was answered with, as the one its kind carries.
trait Observed: Sized {
    fn observed(outcome: Outcome) -> Option<Self>;
}

macro_rules! observed {
    ($($data:ident => $variant:ident),* $(,)?) => {$(
        impl Observed for $data {
            fn observed(outcome: Outcome) -> Option<Self> {
                match outcome {
                    Outcome::$variant(observed) => Some(observed),
                    _ => None,
                }
            }
        }
    )*};
}

observed! {
    Creating_Data => Creating,
    Reporting_Data => Reporting,
    Starting_Data => Starting,
    Prompting_Data => Prompting,
    Pressing_Data => Pressing,
    Closing_Data => Closing,
    Listing_Data => Listing,
}

impl<Carrying: Emitter> Capsule<Carrying> {
    pub fn new(
        configuration: CompleteConfiguration,
        configuration_file: ConfigurationFile,
        emitter: Carrying,
        admission: ValidAdmission,
    ) -> Self {
        Self {
            held: Arc::new(Held {
                matrix: Mutex::new(Matrix { configuration }),
                emitter,
                configuration_file,
                bounds: Arc::new(Bounds { admission }),
            }),
        }
    }

    /// The bounds its public socket is served within.
    pub fn bounds(&self) -> Arc<Bounds> {
        Arc::clone(&self.held.bounds)
    }

    /// The configuration the Nexus holds now.
    pub fn configuration(&self) -> Configuration {
        self.matrix().configuration.configuration()
    }

    fn matrix(&self) -> MutexGuard<'_, Matrix> {
        self.held
            .matrix
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn herdr(&self) -> Herdr {
        self.matrix().configuration.herdr().clone()
    }

    fn model_id(&self, model: &capsule::signal::Model) -> ModelId {
        self.matrix().configuration.model_id(model).clone()
    }

    /// A Start that stops after its pane was made closes the pane, whatever
    /// the close's own outcome is, and answers as it was going to. It closes
    /// through the herdr that made the pane.
    fn abandoned(&self, herdr: &Herdr, pane: &Pane, answer: Output) -> Output {
        let _ = self.held.emitter.emit(Emission::PaneClose(PaneClose_Data {
            herdr: herdr.clone(),
            pane: pane.clone(),
        }));
        answer
    }

    /// One emission's outcome, as its own kind, or the output that tells it
    /// was not observed.
    fn emitted<Kind: Observed>(&self, emission: Emission) -> Result<Kind, Output> {
        match self.held.emitter.emit(emission) {
            Ok(outcome) => {
                Kind::observed(outcome).ok_or(Output::Unobserved(Unobserved::Unanswered))
            }
            Err(unobserved) => Err(Output::Unobserved(unobserved)),
        }
    }
}

/// The public signal: each input is its emissions, in order, and the first
/// refusal is its answer.
impl<Carrying: Emitter> capsule::signal::Answering for Capsule<Carrying> {
    fn start(&self, start: &Start_Data) -> Result<Pane, Output> {
        // Codex takes no id to begin a session: it makes its own. A Start
        // that names one for it is refused before any emission.
        if let (Harness::Codex, Some(Launch::Begin(_))) = (&start.harness, &start.launch_option) {
            return Err(Output::Unlaunchable);
        }
        let model_id = self.model_id(&start.model);
        let herdr = self.herdr();
        let pane = match self.emitted(Emission::WorkspaceCreate(WorkspaceCreate_Data {
            herdr: herdr.clone(),
            session: start.session.clone(),
            directory: start.directory.clone(),
            thread_name: start.thread_name.clone(),
        }))? {
            Creating_Data::Created(pane) => pane,
            Creating_Data::Uncreated(status) => return Err(Output::Unstarted(status)),
        };
        // From here a pane exists: whatever refuses or goes unobserved, the
        // Start leaves no pane behind.
        match self.emitted(Emission::PaneReport(PaneReport_Data {
            herdr: herdr.clone(),
            pane: pane.clone(),
            thread_name: start.thread_name.clone(),
        })) {
            Ok(Reporting_Data::Reported) => {}
            Ok(Reporting_Data::Unreported(status)) => {
                return Err(self.abandoned(&herdr, &pane, Output::Unstarted(status)));
            }
            Err(output) => return Err(self.abandoned(&herdr, &pane, output)),
        }
        match self.emitted(Emission::AgentStart(AgentStart_Data {
            herdr: herdr.clone(),
            pane: pane.clone(),
            harness: start.harness.clone(),
            model: start.model.clone(),
            model_id,
            launch_option: start.launch_option.clone(),
        })) {
            Ok(Starting_Data::Started) => Ok(pane),
            Ok(Starting_Data::Unstarted(status)) => {
                Err(self.abandoned(&herdr, &pane, Output::Unstarted(status)))
            }
            Err(output) => Err(self.abandoned(&herdr, &pane, output)),
        }
    }

    fn prompt(&self, prompt: &Prompt_Data) -> Result<(), Output> {
        match self.emitted(Emission::AgentPrompt(AgentPrompt_Data {
            herdr: self.herdr(),
            pane: prompt.pane.clone(),
            message: prompt.message.clone(),
        }))? {
            Prompting_Data::Prompted => Ok(()),
            Prompting_Data::Unprompted(status) => Err(Output::Unprompted(status)),
        }
    }

    fn press(&self, press: &Press_Data) -> Result<(), Output> {
        match self.emitted(Emission::SendKeys(SendKeys_Data {
            herdr: self.herdr(),
            pane: press.pane.clone(),
            key_vector: press.key_vector.clone(),
        }))? {
            Pressing_Data::Pressed => Ok(()),
            Pressing_Data::Unpressed(status) => Err(Output::Unpressed(status)),
        }
    }

    fn close(&self, pane: &Pane) -> Result<(), Output> {
        match self.emitted(Emission::PaneClose(PaneClose_Data {
            herdr: self.herdr(),
            pane: pane.clone(),
        }))? {
            Closing_Data::Closed => Ok(()),
            Closing_Data::Unclosed(status) => Err(Output::Unclosed(status)),
        }
    }

    /// Herdr is the master of the panes: the answer is what its translator
    /// lists, as it is.
    fn list(&self, session: &Session) -> Result<Vec<Known>, Output> {
        match self.emitted(Emission::AgentList(AgentList_Data {
            herdr: self.herdr(),
            session: session.clone(),
        }))? {
            Listing_Data::Listed(listed) => Ok(listed),
            Listing_Data::Unlisted(status) => Err(Output::Unlisted(status)),
        }
    }
}

/// The meta signal: a Configure writes the changed configuration whole where
/// it is kept, and only then changes the Matrix. A configuration that cannot
/// be written changes nothing, and is answered `Unconfigured`.
impl<Carrying: Emitter> capsule::meta::Answering for Capsule<Carrying> {
    fn configure(&self, set: &Set) -> Result<Set, capsule::meta::Output> {
        let mut matrix = self.matrix();
        let changed = match set {
            Set::Herdr(herdr) => matrix.configuration.with_herdr(herdr.clone()),
            Set::Latest(latest) => matrix.configuration.with_latest(latest.clone()),
        };
        self.held
            .configuration_file
            .write(&changed)
            .map_err(|_| capsule::meta::Output::Unconfigured)?;
        matrix.configuration = changed;
        Ok(set.clone())
    }
}

impl<Carrying: Emitter> MetaAnswering for Capsule<Carrying> {
    type Component = CapsuleNexus;
    type Query = capsule_nexus_wire::meta_call::Input;
    type Response = capsule_nexus_wire::meta_call::Output;
    type State = Infallible;
    type Change = Infallible;

    fn answer(&self, query: Self::Query) -> Reply<Self::Response, Infallible, Infallible> {
        let capsule_nexus_wire::meta_call::Input::Call(call) = query;
        let output = capsule::meta::Answerable::answer(&call.meta_input.0, self);
        Reply::Once(capsule_nexus_wire::meta_call::Output::Answered(
            capsule_nexus_wire::meta_payload::Output(output),
        ))
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Self::Response {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}

/// The public socket keeps nobody out: the translator and a caller that
/// reaches the socket directly each have the one authority there is.
impl<Carrying: Emitter> PeerAdmitting for Capsule<Carrying> {
    type Authority = ();

    fn translator() {}

    fn peer(&self, _caller: &Caller) {}
}

impl<Carrying: Emitter> PublicServing for Capsule<Carrying> {
    type Component = CapsuleNexus;
    type Query = public_call::Input;
    type Response = public_call::Output;
    type Output = Output;
    type State = Infallible;
    type Change = Infallible;
    type Configuration = Bounds;
    type Authority = ();
    type Grant = ();
    type Input = capsule::signal::Input;

    fn configuration(&self) -> Option<Arc<Bounds>> {
        Some(Arc::clone(&self.held.bounds))
    }

    fn admitted(
        &self,
        _authority: &(),
        _caller: &Caller,
        query: public_call::Input,
    ) -> Option<((), capsule::signal::Input)> {
        let public_call::Input::Call(call) = query;
        Some(((), call.public_input.0))
    }

    fn answer(
        &self,
        _grant: (),
        input: capsule::signal::Input,
        _configuration: Arc<Bounds>,
    ) -> Reply<Output, Infallible, Infallible> {
        Reply::Once(capsule::signal::Answerable::answer(&input, self))
    }

    fn carried(&self, _grant: &(), _closing: &Arc<SubscriptionClosing>) -> bool {
        true
    }

    fn answered(output: Output) -> public_call::Output {
        public_call::Output::Answered(public_payload::Output(output))
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Output {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capsule::meta::Answerable as MetaAnswerable;
    use capsule::signal::{
        Answerable, Directory, Harness, Input, Key, Latest, Milliseconds, Model, PaneId, Program,
        QuintupleEffort, SextupleEffort,
    };
    use harness::{Launch, SessionId};
    use loom::{Aspect, Domain, Faculty, ThreadName};
    use std::collections::VecDeque;

    /// An emitter that answers from a script and keeps what it was asked.
    struct Scripted {
        asked: Mutex<Vec<Emission>>,
        answers: Mutex<VecDeque<Result<Outcome, Unobserved>>>,
    }

    impl Scripted {
        fn answering(answers: Vec<Result<Outcome, Unobserved>>) -> Self {
            Self {
                asked: Mutex::new(Vec::new()),
                answers: Mutex::new(answers.into()),
            }
        }
    }

    impl Emitter for Arc<Scripted> {
        fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved> {
            self.asked.lock().unwrap().push(emission);
            self.answers
                .lock()
                .unwrap()
                .pop_front()
                .expect("an answer was scripted for each emission")
        }
    }

    fn admission() -> ValidAdmission {
        ValidAdmission {
            deadline: Duration::from_secs(1),
            frame_capacity: 1 << 20,
            retry_delay: Duration::from_millis(5),
        }
    }

    fn herdr() -> Herdr {
        Herdr {
            program: Program("/example/bin/herdr".into()),
            milliseconds: Milliseconds(120_000),
        }
    }

    fn thread_name() -> ThreadName {
        ThreadName {
            domain: Domain("Test".into()),
            aspect: Aspect::Spiritual(Faculty("Capsule".into())),
        }
    }

    fn haiku() -> Model {
        Model::Haiku(QuintupleEffort::High)
    }

    /// The Latest of the model, as the one the Latest's own variant is.
    fn latest(model: &Model, id: &str) -> Latest {
        let id = ModelId(id.into());
        match model {
            Model::Fable(_) => Latest::Fable(id),
            Model::Opus(_) => Latest::Opus(id),
            Model::Sonnet(_) => Latest::Sonnet(id),
            Model::Haiku(_) => Latest::Haiku(id),
            Model::Astra(_) => Latest::Astra(id),
            Model::Sol(_) => Latest::Sol(id),
            Model::Luna(_) => Latest::Luna(id),
            Model::Terra(_) => Latest::Terra(id),
        }
    }

    /// One Latest for every Model, each named by the model's own id.
    fn every_latest() -> Vec<Latest> {
        capsule::EVERY_MODEL
            .iter()
            .map(|model| latest(model, &format!("{model:?}-id")))
            .collect()
    }

    fn directory(label: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("capsule-daemon-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("test directory");
        path
    }

    fn nexus(
        label: &str,
        latest_vector: Vec<Latest>,
        answers: Vec<Result<Outcome, Unobserved>>,
    ) -> (Capsule<Arc<Scripted>>, Arc<Scripted>, std::path::PathBuf) {
        let scripted = Arc::new(Scripted::answering(answers));
        let state = directory(label);
        let mut every = every_latest();
        every.extend(latest_vector);
        let capsule = Capsule::new(
            CompleteConfiguration::of(&Configuration {
                herdr: herdr(),
                latest_vector: every,
            })
            .expect("one Latest for every Model"),
            ConfigurationFile::in_state(&state),
            Arc::clone(&scripted),
            admission(),
        );
        (capsule, scripted, state)
    }

    fn pane(identity: &str) -> Pane {
        Pane {
            session: Session("main".into()),
            pane_id: PaneId(identity.into()),
        }
    }

    fn start() -> Start_Data {
        Start_Data {
            session: Session("main".into()),
            thread_name: thread_name(),
            harness: Harness::Claude,
            model: haiku(),
            directory: Directory("/work".into()),
            launch_option: None,
        }
    }

    fn created(identity: &str) -> Result<Outcome, Unobserved> {
        Ok(Outcome::Creating(Creating_Data::Created(pane(identity))))
    }

    fn reported() -> Result<Outcome, Unobserved> {
        Ok(Outcome::Reporting(Reporting_Data::Reported))
    }

    fn started() -> Result<Outcome, Unobserved> {
        Ok(Outcome::Starting(Starting_Data::Started))
    }

    fn known(identity: &str, model: Option<Model>) -> Known {
        Known {
            pane: pane(identity),
            harness: Harness::Claude,
            thread_name_option: Some(thread_name()),
            model_option: model,
        }
    }

    fn closed() -> Result<Outcome, Unobserved> {
        Ok(Outcome::Closing(Closing_Data::Closed))
    }

    fn close_of(identity: &str) -> Emission {
        Emission::PaneClose(PaneClose_Data {
            herdr: herdr(),
            pane: pane(identity),
        })
    }

    #[test]
    fn start_emits_three_emissions_and_answers_the_pane() {
        let (capsule, scripted, state) = nexus(
            "start",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![created("w:p"), reported(), started()],
        );
        let begun = Launch::Begin(SessionId("one".into()));
        let answer = Input::Start(Start_Data {
            launch_option: Some(begun.clone()),
            ..start()
        })
        .answer(&capsule);
        assert_eq!(answer, Output::Started(pane("w:p")));
        let asked = scripted.asked.lock().unwrap();
        assert_eq!(
            *asked,
            vec![
                Emission::WorkspaceCreate(WorkspaceCreate_Data {
                    herdr: herdr(),
                    session: Session("main".into()),
                    directory: Directory("/work".into()),
                    thread_name: thread_name(),
                }),
                Emission::PaneReport(PaneReport_Data {
                    herdr: herdr(),
                    pane: pane("w:p"),
                    thread_name: thread_name(),
                }),
                Emission::AgentStart(AgentStart_Data {
                    herdr: herdr(),
                    pane: pane("w:p"),
                    harness: Harness::Claude,
                    model: haiku(),
                    model_id: ModelId("claude-haiku-5-5".into()),
                    launch_option: Some(begun),
                }),
            ]
        );
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_codex_start_that_names_a_session_to_begin_is_unlaunchable_and_emits_nothing() {
        let (capsule, scripted, state) = nexus(
            "unlaunchable",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![],
        );
        let answer = Input::Start(Start_Data {
            harness: Harness::Codex,
            launch_option: Some(Launch::Begin(SessionId("one".into()))),
            ..start()
        })
        .answer(&capsule);
        assert_eq!(answer, Output::Unlaunchable);
        assert!(scripted.asked.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_start_refused_at_the_report_closes_the_pane_it_made_and_answers_unstarted() {
        let (capsule, scripted, state) = nexus(
            "refused-report",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![
                created("w:p"),
                Ok(Outcome::Reporting(Reporting_Data::Unreported(7))),
                Ok(Outcome::Closing(Closing_Data::Unclosed(9))),
            ],
        );
        assert_eq!(Input::Start(start()).answer(&capsule), Output::Unstarted(7));
        let asked = scripted.asked.lock().unwrap();
        assert_eq!(asked.len(), 3);
        assert_eq!(asked[2], close_of("w:p"));
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_start_refused_at_the_agent_closes_the_pane_it_made_and_answers_unstarted() {
        let (capsule, scripted, state) = nexus(
            "refused-agent",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![
                created("w:p"),
                reported(),
                Ok(Outcome::Starting(Starting_Data::Unstarted(19))),
                closed(),
            ],
        );
        assert_eq!(
            Input::Start(start()).answer(&capsule),
            Output::Unstarted(19)
        );
        let asked = scripted.asked.lock().unwrap();
        assert_eq!(asked.len(), 4);
        assert_eq!(asked[3], close_of("w:p"));
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_start_unobserved_after_its_pane_was_made_closes_the_pane() {
        let (capsule, scripted, state) = nexus(
            "unobserved-after",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![created("w:p"), Err(Unobserved::Unanswered), closed()],
        );
        assert_eq!(
            Input::Start(start()).answer(&capsule),
            Output::Unobserved(Unobserved::Unanswered)
        );
        let asked = scripted.asked.lock().unwrap();
        assert_eq!(asked.len(), 3);
        assert_eq!(asked[2], close_of("w:p"));
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_workspace_refused_leaves_no_pane_to_close() {
        let (capsule, scripted, state) = nexus(
            "refused-workspace",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![Ok(Outcome::Creating(Creating_Data::Uncreated(3)))],
        );
        assert_eq!(Input::Start(start()).answer(&capsule), Output::Unstarted(3));
        assert_eq!(scripted.asked.lock().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_configuration_without_a_latest_for_every_model_is_refused() {
        let opus = latest(&Model::Opus(QuintupleEffort::Low), "claude-opus-5-5");
        assert_eq!(
            CompleteConfiguration::of(&Configuration {
                herdr: herdr(),
                latest_vector: vec![opus],
            }),
            Err(capsule::EVERY_MODEL
                .iter()
                .filter(|model| !matches!(model, Model::Opus(_)))
                .cloned()
                .collect())
        );
    }

    #[test]
    fn a_start_finds_the_latest_of_its_model_whatever_its_effort() {
        let (capsule, scripted, state) = nexus(
            "effort",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![created("w:p"), reported(), started()],
        );
        let begun = Input::Start(Start_Data {
            model: Model::Haiku(QuintupleEffort::Max),
            ..start()
        })
        .answer(&capsule);
        assert_eq!(begun, Output::Started(pane("w:p")));
        let asked = scripted.asked.lock().unwrap();
        let Emission::AgentStart(agent) = &asked[2] else {
            panic!("the third emission starts the agent");
        };
        assert_eq!(agent.model, Model::Haiku(QuintupleEffort::Max));
        assert_eq!(agent.model_id, ModelId("claude-haiku-5-5".into()));
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn an_emission_the_lane_could_not_complete_is_unobserved() {
        let (capsule, _scripted, state) = nexus(
            "unobserved",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![Err(Unobserved::Unanswered)],
        );
        assert_eq!(
            Input::Start(start()).answer(&capsule),
            Output::Unobserved(Unobserved::Unanswered)
        );
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn prompt_and_press_carry_their_emission_and_their_refusal() {
        let (capsule, scripted, state) = nexus(
            "prompt",
            vec![],
            vec![
                Ok(Outcome::Prompting(Prompting_Data::Prompted)),
                Ok(Outcome::Prompting(Prompting_Data::Unprompted(3))),
                Ok(Outcome::Pressing(Pressing_Data::Pressed)),
                Ok(Outcome::Pressing(Pressing_Data::Unpressed(4))),
            ],
        );
        let prompt = Input::Prompt(Prompt_Data {
            pane: pane("w:p"),
            message: message::signal::Message::Notice("The fix is landed.".into()),
        });
        assert_eq!(prompt.answer(&capsule), Output::Prompted);
        assert_eq!(prompt.answer(&capsule), Output::Unprompted(3));
        let press = Input::Press(Press_Data {
            pane: pane("w:p"),
            key_vector: vec![Key::Escape],
        });
        assert_eq!(press.answer(&capsule), Output::Pressed);
        assert_eq!(press.answer(&capsule), Output::Unpressed(4));
        assert_eq!(scripted.asked.lock().unwrap().len(), 4);
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn list_answers_what_the_translator_lists_and_may_be_refused() {
        let listed = vec![known("w:1", Some(haiku())), known("w:3", None)];
        let (capsule, scripted, state) = nexus(
            "list",
            vec![],
            vec![
                Ok(Outcome::Listing(Listing_Data::Listed(listed.clone()))),
                Ok(Outcome::Listing(Listing_Data::Unlisted(2))),
            ],
        );
        assert_eq!(
            Input::List(Session("main".into())).answer(&capsule),
            Output::Listed(listed)
        );
        assert_eq!(
            Input::List(Session("main".into())).answer(&capsule),
            Output::Unlisted(2)
        );
        assert_eq!(
            scripted.asked.lock().unwrap()[0],
            Emission::AgentList(AgentList_Data {
                herdr: herdr(),
                session: Session("main".into()),
            })
        );
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn close_emits_the_close_and_a_refusal_is_its_answer() {
        let (capsule, scripted, state) = nexus(
            "close",
            vec![],
            vec![
                Ok(Outcome::Closing(Closing_Data::Unclosed(5))),
                Ok(Outcome::Closing(Closing_Data::Closed)),
            ],
        );
        assert_eq!(
            Input::Close(pane("w:p")).answer(&capsule),
            Output::Unclosed(5)
        );
        assert_eq!(Input::Close(pane("w:p")).answer(&capsule), Output::Closed);
        assert_eq!(scripted.asked.lock().unwrap()[1], close_of("w:p"));
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn configure_latest_replaces_the_one_of_its_model_and_is_kept_in_the_file() {
        let (capsule, _scripted, state) = nexus(
            "configure",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![],
        );
        let configure = |set: Set| capsule::meta::Input::Configure(set).answer(&capsule);
        let replacement = latest(&haiku(), "claude-haiku-5-6");
        assert_eq!(
            configure(Set::Latest(replacement.clone())),
            capsule::meta::Output::Configured(Set::Latest(replacement.clone()))
        );
        let sol = latest(&Model::Sol(SextupleEffort::Medium), "gpt-6.2-sol");
        configure(Set::Latest(sol.clone()));
        let other = Herdr {
            program: Program("/other/herdr".into()),
            milliseconds: Milliseconds(5_000),
        };
        configure(Set::Herdr(other.clone()));
        // The others are retained, in their order; each replacement is
        // pushed.
        let expected = Configuration {
            herdr: other,
            latest_vector: every_latest()
                .into_iter()
                .filter(|held| !matches!(held, Latest::Haiku(_) | Latest::Sol(_)))
                .chain([replacement, sol])
                .collect(),
        };
        assert_eq!(capsule.configuration(), expected);
        assert_eq!(
            ConfigurationFile::in_state(&state)
                .read()
                .expect("the file")
                .configuration(),
            expected
        );
        let _ = std::fs::remove_dir_all(state);
    }

    #[test]
    fn a_configure_that_cannot_be_written_is_unconfigured_and_changes_nothing() {
        let (capsule, scripted, state) = nexus(
            "unconfigured",
            vec![latest(&haiku(), "claude-haiku-5-5")],
            vec![created("w:p"), reported(), started()],
        );
        let before = capsule.configuration();
        // The state directory is gone: the file cannot be written.
        std::fs::remove_dir_all(&state).expect("remove the state directory");
        let configure = |set: Set| capsule::meta::Input::Configure(set).answer(&capsule);
        assert_eq!(
            configure(Set::Latest(latest(&haiku(), "claude-haiku-5-6"))),
            capsule::meta::Output::Unconfigured
        );
        assert_eq!(
            configure(Set::Herdr(Herdr {
                program: Program("/other/herdr".into()),
                milliseconds: Milliseconds(5_000),
            })),
            capsule::meta::Output::Unconfigured
        );
        assert_eq!(capsule.configuration(), before);
        // The Matrix still starts a pane with the id and the herdr it had.
        assert_eq!(
            Input::Start(start()).answer(&capsule),
            Output::Started(pane("w:p"))
        );
        let asked = scripted.asked.lock().unwrap();
        let Emission::AgentStart(agent) = &asked[2] else {
            panic!("the third emission starts the agent");
        };
        assert_eq!(agent.herdr, herdr());
        assert_eq!(agent.model_id, ModelId("claude-haiku-5-5".into()));
    }
}
