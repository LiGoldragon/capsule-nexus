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
    Herdr, Known, ModelId, Output, Pane, Press_Data, Prompt_Data, Session, Start_Data,
};
use capsule_nexus_wire::configuration::ConfigurationFile;
use capsule_nexus_wire::{CapsuleNexus, ValidAdmission};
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
    configuration: Configuration,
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
        configuration: Configuration,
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
        self.matrix().configuration.clone()
    }

    fn matrix(&self) -> MutexGuard<'_, Matrix> {
        self.held
            .matrix
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn herdr(&self) -> Herdr {
        self.matrix().configuration.herdr.clone()
    }

    fn model_id(&self, model: &capsule::signal::Model) -> Option<ModelId> {
        self.matrix()
            .configuration
            .latests
            .model_id_of_model_variant(model)
            .cloned()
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
        // A Start whose harness does not take its launch is refused before
        // any emission.
        if let Some(launch) = &start.launch_option {
            if !start.harness.takes(launch) {
                return Err(Output::Unlaunchable);
            }
        }
        // A model with no Latest has no id to start with.
        let Some(model_id) = self.model_id(&start.model) else {
            return Err(Output::Unlaunchable);
        };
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
            Set::Latest(latest) => Configuration {
                herdr: matrix.configuration.herdr.clone(),
                latests: matrix
                    .configuration
                    .latests
                    .with_latest_replacing_model_variant(latest.clone()),
            },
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
    type Query = capsule::meta::Input;
    type Response = capsule::meta::Output;
    type State = Infallible;
    type Change = Infallible;

    fn answer(&self, query: Self::Query) -> Reply<Self::Response, Infallible, Infallible> {
        Reply::Once(capsule::meta::Answerable::answer(&query, self))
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
    type Query = capsule::signal::Input;
    type Response = Output;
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
        query: capsule::signal::Input,
    ) -> Option<((), capsule::signal::Input)> {
        Some(((), query))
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

    fn answered(output: Output) -> Output {
        output
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Output {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}
