//! The Capsule Nexus daemon: its configuration lifecycle, its actor and the
//! bodies its sockets are served with. The serving itself is every Nexus's,
//! in `nexus-serving`.

use capsule_nexus_core::Owning;
mod observation;
use observation::ReadingHerdr;

use capsule_nexus_wire::CapsuleNexus;
use meta_signal_capsule_nexus::{BootstrapRefusal, Message, SocketPath};
use nexus_serving::{
    EmissionLane, Emitting, Listeners, Listening, MetaAnswering, PeerAdmitting, PublicServing,
    Reply, SubscriptionClosing, TransportBounded, Unobserved,
};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

#[cfg(test)]
use nexus_serving::ConnectionServing;

/// The Capsule Nexus's four socket paths in its place.
pub type SocketPaths = nexus_serving::SocketPaths<CapsuleNexus>;

/// One accepted public connection, with the authority it was admitted under.
pub type AcceptedPublic = nexus_serving::AcceptedPublic<PublicAuthority>;

/// One public connection, served with the Dispatcher's bodies.
pub type PublicConnection = nexus_serving::PublicConnection<Dispatcher>;

pub struct Bootstrap {
    listeners: Listeners<CapsuleNexus>,
    store: Arc<ConfigurationStore>,
}

impl Bootstrap {
    pub fn bind(
        place: &shared_translator::placement::Place,
        admission: capsule_nexus_wire::ValidAdmission,
        translator_peer: shared_translator::PeerIdentity,
    ) -> std::io::Result<Self> {
        Ok(Self {
            listeners: Listeners::bind(place, admission, translator_peer)?,
            store: Arc::new(ConfigurationStore::default()),
        })
    }

    pub fn configure(
        &self,
        setting: meta_signal_capsule_nexus::Set,
    ) -> core_meta_capsule_nexus::Output {
        let mut staged = None;
        let response = self.store.configure(setting, || {
            let listener = self
                .listeners
                .stage_public()
                .map_err(|error| BootstrapRefusal {
                    socket_path: SocketPath(self.listeners.paths().public.display().to_string()),
                    message: Message(error.to_string()),
                })?;
            staged = Some(listener);
            Ok(())
        });
        if let Some(listener) = staged {
            self.listeners.publish_public(listener);
        }
        response
    }

    pub fn snapshot(&self) -> Option<Arc<ReadyCoreConfiguration>> {
        self.store.snapshot()
    }

    pub fn configuration_store(&self) -> Arc<ConfigurationStore> {
        Arc::clone(&self.store)
    }

    /// The next meta connection, to be served on
    /// the runtime by [`MetaConnection`].
    pub fn accept_meta(&self) -> std::io::Result<std::os::unix::net::UnixStream> {
        self.listeners.accept_meta()
    }

    pub fn accept_public(&self) -> std::io::Result<AcceptedPublic> {
        self.listeners.accept_public(&*self.store)
    }

    pub fn paths(&self) -> &SocketPaths {
        self.listeners.paths()
    }

    pub fn admission(&self) -> capsule_nexus_wire::ValidAdmission {
        self.listeners.admission()
    }
}

/// One meta connection, served with the meta surface's bodies.
pub type MetaConnection = nexus_serving::MetaConnection<MetaSurface>;

/// The meta surface, the root of the Nexus: a Configure sets one field of
/// the configuration, before the Nexus is ready as after, and a pane input
/// acts on any pane, whoever owns it, once the Nexus is ready.
pub struct MetaSurface {
    bootstrap: Arc<Bootstrap>,
    dispatcher: Dispatcher,
}

impl MetaSurface {
    pub fn new(bootstrap: Arc<Bootstrap>, dispatcher: Dispatcher) -> Self {
        Self {
            bootstrap,
            dispatcher,
        }
    }

    fn answered(output: core_meta_capsule_nexus::Output) -> capsule_nexus_wire::meta_call::Output {
        capsule_nexus_wire::meta_call::Output::Answered(capsule_nexus_wire::meta_payload::Output(
            output,
        ))
    }
}

/// The meta socket's bodies: every exchange is a Call carrying its Caller,
/// answered once or, for a Subscribe, with the stream of the session's
/// panes. The contract's own dispatch names the answer of each input.
impl MetaAnswering for MetaSurface {
    type Component = CapsuleNexus;
    type Query = capsule_nexus_wire::meta_call::Input;
    type Response = capsule_nexus_wire::meta_call::Output;
    type State = signal_capsule_nexus::Panes;
    type Change = signal_capsule_nexus::Known;

    fn answer(
        &self,
        input: Self::Query,
    ) -> Reply<Self::Response, signal_capsule_nexus::Panes, signal_capsule_nexus::Known> {
        use core_meta_capsule_nexus::{Answer, Answerable};
        let capsule_nexus_wire::meta_call::Input::Call(call) = input;
        let root = RootCall {
            surface: self,
            caller: &call.caller,
        };
        match call.meta_input.0.answer(&root) {
            Answer::Once(output) => Reply::Once(Self::answered(output)),
            Answer::Subscribed(stream) => Reply::Subscribed(stream),
        }
    }

    fn subscribed(
        frame: signal::Frame<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>,
    ) -> Self::Response {
        Self::answered(core_meta_capsule_nexus::Output::Subscribed(frame))
    }
}

/// One meta call: the root of the Nexus, acting for the login its envelope
/// carries.
struct RootCall<'a> {
    surface: &'a MetaSurface,
    caller: &'a shared_translator::Caller,
}

impl RootCall<'_> {
    /// The configuration of a ready Nexus. Before it is ready there is no
    /// herdr to call, so a pane call is unobserved, never submitted.
    fn ready(&self) -> Result<Arc<ReadyCoreConfiguration>, Unobserved> {
        self.surface
            .bootstrap
            .snapshot()
            .ok_or(Unobserved::Unsubmitted)
    }

    /// Attempts a pane operation as the root: on any pane, no owner
    /// compared, and a pane it creates recorded under the caller's login.
    fn attempt(
        &self,
        operation: capsule_nexus_core::generated::operation::Operation,
    ) -> capsule_nexus_core::Completion {
        let configuration = self.ready()?;
        self.surface
            .dispatcher
            .attempt(Actor::Root(self.caller.user_id), operation, configuration)
    }
}

impl core_meta_capsule_nexus::Answering for RootCall<'_> {
    fn configure(
        &self,
        set: &meta_signal_capsule_nexus::Set,
    ) -> Result<core_meta_capsule_nexus::Configured_Data, core_meta_capsule_nexus::Output> {
        match self.surface.bootstrap.configure(set.clone()) {
            core_meta_capsule_nexus::Output::Configured(configured) => Ok(configured),
            refusal => Err(refusal),
        }
    }

    fn create(
        &self,
        workspace: &signal_capsule_nexus::Workspace,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::Operation;
        self.attempt(Operation::Creating(workspace.clone()))
            .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn start(
        &self,
        start: &core_meta_capsule_nexus::Start_Data,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::{Operation, Starting_Data};
        self.attempt(Operation::Starting(Starting_Data {
            pane: start.pane.clone(),
            command: start.command.clone(),
            label: start.label.clone(),
        }))
        .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn prompt(
        &self,
        prompt: &core_meta_capsule_nexus::Prompt_Data,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::{Operation, Prompting_Data};
        self.attempt(Operation::Prompting(Prompting_Data {
            pane: prompt.pane.clone(),
            text: prompt.text.clone(),
        }))
        .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn press(
        &self,
        press: &core_meta_capsule_nexus::Press_Data,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::{Operation, Pressing_Data};
        self.attempt(Operation::Pressing(Pressing_Data {
            pane: press.pane.clone(),
            keys: press.keys.clone(),
        }))
        .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn close(
        &self,
        pane: &signal_capsule_nexus::Pane,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::Operation;
        self.attempt(Operation::Closing(pane.clone()))
            .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn list(
        &self,
        session: &signal_capsule_nexus::Session,
    ) -> Result<signal_capsule_nexus::Outcome, core_meta_capsule_nexus::Output> {
        use capsule_nexus_core::generated::operation::Operation;
        self.attempt(Operation::Listing(session.clone()))
            .map_err(core_meta_capsule_nexus::Output::Unobserved)
    }

    fn subscribe(
        &self,
        session: &signal_capsule_nexus::Session,
    ) -> Result<
        signal::Stream<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>,
        core_meta_capsule_nexus::Output,
    > {
        self.ready()
            .map_err(core_meta_capsule_nexus::Output::Unobserved)?;
        self.surface
            .dispatcher
            .open_subscription(session.clone())
            .map_err(core_meta_capsule_nexus::Output::SubscribeRefused)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublicAuthority {
    Unbound,
    Translator,
    Peer {
        peer_id: shared_translator::PeerId,
        generation: u64,
    },
}

/// The public socket admits, besides the paired translator, each peer bound
/// by a meta Configure, under the generation it was bound with.
impl PeerAdmitting for ConfigurationStore {
    type Authority = PublicAuthority;

    fn translator() -> PublicAuthority {
        PublicAuthority::Translator
    }

    fn peer(&self, caller: &shared_translator::Caller) -> PublicAuthority {
        self.peer_for(caller)
            .map_or(PublicAuthority::Unbound, |(peer_id, generation)| {
                PublicAuthority::Peer {
                    peer_id,
                    generation,
                }
            })
    }
}

/// Who an attempt acts for. A caller of the ordinary surface acts as an
/// owner, on the panes it owns; a caller of the meta surface acts as the root
/// of the Nexus, on any pane.
#[derive(Clone, Debug)]
pub enum Actor {
    Owner(shared_translator::Principal),
    /// The login the call's envelope carries.
    Root(shared_translator::UserId),
}

impl Actor {
    /// Who a pane this actor creates is recorded under: the owner itself, or
    /// the root's login.
    fn principal(&self) -> shared_translator::Principal {
        match self {
            Self::Owner(principal) => principal.clone(),
            Self::Root(user_id) => shared_translator::Principal::Login(*user_id),
        }
    }

    /// The panes this actor reaches.
    fn reach(&self) -> capsule_nexus_core::Reach {
        match self {
            Self::Owner(principal) => capsule_nexus_core::Reach::Owned(principal.owner()),
            Self::Root(_) => capsule_nexus_core::Reach::Every,
        }
    }
}

/// Observation belongs to the session; on the ordinary surface a pane
/// operation needs an owner.
pub enum ResolvedCall {
    Observe(signal_capsule_nexus::Session),
    Owned(
        shared_translator::Principal,
        capsule_nexus_core::generated::operation::Operation,
    ),
    UnboundPeer,
}

/// The public socket's bodies: every exchange is a Call carrying its Caller,
/// admitted under the connection's authority, attempted on the state the
/// [`Capsule`] actor owns, and answered once or, for a Subscribe, with the
/// stream of the session's panes.
impl PublicServing for Dispatcher {
    type Component = CapsuleNexus;
    type Query = capsule_nexus_wire::public_call::Input;
    type Response = capsule_nexus_wire::public_call::Output;
    type Output = signal_capsule_nexus::Output;
    type State = signal_capsule_nexus::Panes;
    type Change = signal_capsule_nexus::Known;
    type Configuration = ReadyCoreConfiguration;
    type Authority = PublicAuthority;
    type Grant = ();
    type Input = ResolvedCall;

    fn configuration(&self) -> Option<Arc<ReadyCoreConfiguration>> {
        self.configuration.snapshot()
    }

    fn admitted(
        &self,
        authority: &PublicAuthority,
        caller: &shared_translator::Caller,
        query: Self::Query,
    ) -> Option<(Self::Grant, ResolvedCall)> {
        let capsule_nexus_wire::public_call::Input::Call(call) = query;
        let attempt = match operation(call.public_input.0) {
            Ok(attempt) => attempt,
            Err(session) => return Some(((), ResolvedCall::Observe(session))),
        };
        let principal = match authority {
            PublicAuthority::Translator => shared_translator::Principal::Login(call.caller.user_id),
            PublicAuthority::Peer {
                peer_id,
                generation,
            } if self.peer_grant_is_current(caller, peer_id, *generation) => {
                if &call.caller != caller {
                    return None;
                }
                shared_translator::Principal::Peer(peer_id.clone())
            }
            PublicAuthority::Unbound | PublicAuthority::Peer { .. } => {
                return Some(((), ResolvedCall::UnboundPeer))
            }
        };
        Some(((), ResolvedCall::Owned(principal, attempt)))
    }

    fn answer(
        &self,
        (): (),
        call: ResolvedCall,
        configuration: Arc<ReadyCoreConfiguration>,
    ) -> Reply<signal_capsule_nexus::Output, signal_capsule_nexus::Panes, signal_capsule_nexus::Known>
    {
        use signal_capsule_nexus::Answer;
        let answer = match call {
            ResolvedCall::Observe(session) => self.observing(session),
            ResolvedCall::Owned(principal, attempt) => {
                Answer::Once(self.owned(principal, attempt, configuration))
            }
            ResolvedCall::UnboundPeer => Answer::Once(signal_capsule_nexus::Output::UnboundPeer),
        };
        match answer {
            Answer::Once(response) => Reply::Once(response),
            Answer::Subscribed(stream) => Reply::Subscribed(stream),
        }
    }

    /// No ownership binding governs a session's observation stream.
    fn carried(&self, _: &(), _: &Arc<SubscriptionClosing>) -> bool {
        true
    }

    fn answered(output: signal_capsule_nexus::Output) -> capsule_nexus_wire::public_call::Output {
        capsule_nexus_wire::public_call::Output::Answered(
            capsule_nexus_wire::public_payload::Output(output),
        )
    }

    fn subscribed(
        frame: signal::Frame<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>,
    ) -> signal_capsule_nexus::Output {
        signal_capsule_nexus::Output::Subscribed(frame)
    }
}

impl TransportBounded for ReadyCoreConfiguration {
    fn transport_timeout(&self) -> Duration {
        self.transport_timeout
    }

    fn frame_capacity(&self) -> signal::FrameCapacity {
        signal::FrameCapacity::from(self.frame_capacity_bytes)
    }
}

pub fn same_login(caller: &shared_translator::Caller) -> bool {
    caller.user_id.0 == i64::from(nix::unistd::getuid().as_raw())
}

/// The public surface of the Nexus: each input attempted on the state its
/// [`Capsule`] actor owns, every external effect emitted between the actor's
/// steps, so no herdr call holds the state.
#[derive(Clone)]
pub struct Dispatcher {
    capsule: kameo::actor::ActorRef<Capsule>,
    emitter: Arc<dyn ExternalEmitter>,
    configuration: Arc<ConfigurationStore>,
    runtime: tokio::runtime::Handle,
}

pub trait ExternalEmitter: Send + Sync {
    fn emit(
        &self,
        configuration: &ReadyCoreConfiguration,
        herdr: emission_capsule_nexus::Herdr,
    ) -> EmissionResult;
}

pub type EmissionResult = Result<emission_capsule_nexus::ExternalOutcome, Unobserved>;

/// The emitter that sends each herdr call to the translator on the emission
/// lane.
struct SocketEmitter {
    lane: EmissionLane,
}

/// The Kameo actor that owns the Capsule's state: Memory, whose records say
/// who owns each pane, and each session's Publisher in its Core, the attempts
/// in flight and each pane's revision. Every reading and change of that state
/// is one of its messages, handled one at a time; the Publisher's state is
/// held there once.
#[derive(kameo::Actor)]
pub struct Capsule {
    core: capsule_nexus_core::Core<capsule_nexus_core::InMemory>,
    reserved: std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
    revisions: std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
    next_reservation: u64,
    instance_id: signal_capsule_nexus::InstanceId,
    next_creation_sequence: i64,
    /// The subscriber capacity every new Publisher is created at, set by the
    /// Configure that resizes the existing ones; the capacity's one holder.
    subscriber_capacity: Option<nexus::Capacity>,
}

/// What a listing captures before it is emitted: each owned pane's revision,
/// the creations pending in the session, and every owner of a pane or a
/// pending creation there.
type Captured = (
    std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
    Vec<capsule_nexus_core::generated::memory::PendingCreation>,
    Vec<signal_capsule_nexus::Owner>,
);

/// The listings a pending creation is adopted from: the panes, and the
/// workspaces herdr holds.
type Adoption = (
    Vec<emission_capsule_nexus::PaneListing>,
    Vec<emission_capsule_nexus::WorkspaceListing>,
);

impl Capsule {
    fn new(instance_id: signal_capsule_nexus::InstanceId) -> Self {
        Self {
            core: capsule_nexus_core::Core::new(capsule_nexus_core::InMemory::default()),
            reserved: std::collections::HashMap::new(),
            revisions: std::collections::HashMap::new(),
            next_reservation: 1,
            instance_id,
            next_creation_sequence: 1,
            subscriber_capacity: None,
        }
    }

    fn finish_reservation(&mut self, pane: &signal_capsule_nexus::Pane, token: u64) {
        let owns = self.reserved.get(pane).copied() == Some(token);
        assert!(owns, "only the reservation token owner may finalize it");
        self.reserved.remove(pane);
    }

    /// Reconciles a listing into Memory, after adopting the creations it
    /// shows, keeping any pane changed since the listing was captured.
    fn reconciled(
        &mut self,
        session: signal_capsule_nexus::Session,
        captured: std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
        pending: Vec<capsule_nexus_core::generated::memory::PendingCreation>,
        adoption: Option<Adoption>,
        external: capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>>,
    ) -> capsule_nexus_core::Completion {
        if let Some((panes, workspaces)) = &adoption {
            adopt_pending_creations(self, &pending, panes, workspaces);
        }
        let protected = protect_newer_state(self, &session, &captured);
        let outcome = self.core.list(session.clone(), protected, external);
        if matches!(outcome, Ok(signal_capsule_nexus::Outcome::Listed(_))) {
            if let Ok(owned) = self.core.owned_in_session(&session) {
                for owned in owned {
                    bump_revision(&mut self.revisions, owned.pane);
                }
            }
        }
        outcome
    }
}

#[kameo::messages]
impl Capsule {
    /// Records a creation as pending under the next creation identifier.
    #[message]
    fn prepare_creation(
        &mut self,
        principal: shared_translator::Principal,
        workspace: signal_capsule_nexus::Workspace,
    ) -> Result<signal_capsule_nexus::CreationId, signal_capsule_nexus::Outcome> {
        let creation_id = signal_capsule_nexus::CreationId {
            instance_id: self.instance_id.clone(),
            sequence: signal_capsule_nexus::Sequence(self.next_creation_sequence),
        };
        let Some(next) = self.next_creation_sequence.checked_add(1) else {
            return Err(signal_capsule_nexus::Outcome::StoreRefused(
                signal_capsule_nexus::StoreRefusal {
                    matrix_refusal: signal_capsule_nexus::MatrixRefusal(
                        signal_capsule_nexus::Message("creation sequence exhausted".into()),
                    ),
                    store_phase: signal_capsule_nexus::StorePhase::BeforeEmission,
                },
            ));
        };
        self.core
            .prepare_creation(capsule_nexus_core::generated::memory::PendingCreation {
                creation_id: creation_id.clone(),
                principal,
                workspace,
            })?;
        self.next_creation_sequence = next;
        Ok(creation_id)
    }

    /// Joins a creation to the pane herdr made for it; the pane's record
    /// takes its owner from the pending creation.
    #[message]
    fn finish_creation(
        &mut self,
        creation_id: signal_capsule_nexus::CreationId,
        external: capsule_nexus_core::ExternalResult<signal_capsule_nexus::Pane>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        let outcome = self.core.create(creation_id, external);
        if let Ok(signal_capsule_nexus::Outcome::Created(pane)) = &outcome {
            self.revisions.insert(pane.clone(), 1);
        }
        Ok(outcome)
    }

    /// Reserves a pane within `reach` for one attempt.
    #[message]
    fn reserve(
        &mut self,
        reach: capsule_nexus_core::Reach,
        pane: signal_capsule_nexus::Pane,
    ) -> Result<u64, signal_capsule_nexus::Outcome> {
        use signal_capsule_nexus::Outcome;
        self.core.preflight(&pane, &reach)?;
        if self.reserved.contains_key(&pane) {
            return Err(Outcome::AttemptInProgress(pane));
        }
        let token = self.next_reservation;
        self.next_reservation = self.next_reservation.wrapping_add(1).max(1);
        self.reserved.insert(pane, token);
        Ok(token)
    }

    #[message]
    fn finish_start(
        &mut self,
        pane: signal_capsule_nexus::Pane,
        token: u64,
        command: signal_capsule_nexus::Command,
        label: signal_capsule_nexus::Label,
        external: capsule_nexus_core::ExternalResult<signal_capsule_nexus::State>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        self.finish_reservation(&pane, token);
        let outcome = self.core.start(pane.clone(), command, label, external);
        if matches!(
            outcome,
            Ok(signal_capsule_nexus::Outcome::Done | signal_capsule_nexus::Outcome::Uncertain)
                | Err(Unobserved::Unanswered)
        ) {
            bump_revision(&mut self.revisions, pane);
        }
        Ok(outcome)
    }

    #[message]
    fn finish_prompt(
        &mut self,
        pane: signal_capsule_nexus::Pane,
        token: u64,
        text: signal_capsule_nexus::Text,
        external: capsule_nexus_core::ExternalResult<()>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        self.finish_reservation(&pane, token);
        let outcome = self.core.prompt(pane.clone(), text, external);
        if matches!(
            outcome,
            Ok(signal_capsule_nexus::Outcome::Done | signal_capsule_nexus::Outcome::Uncertain)
                | Err(Unobserved::Unanswered)
        ) {
            bump_revision(&mut self.revisions, pane);
        }
        Ok(outcome)
    }

    #[message]
    fn finish_press(
        &mut self,
        pane: signal_capsule_nexus::Pane,
        token: u64,
        keys: signal_capsule_nexus::Keys,
        external: capsule_nexus_core::ExternalResult<()>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        self.finish_reservation(&pane, token);
        let outcome = self.core.press(pane.clone(), keys, external);
        if matches!(
            outcome,
            Ok(signal_capsule_nexus::Outcome::Done | signal_capsule_nexus::Outcome::Uncertain)
                | Err(Unobserved::Unanswered)
        ) {
            bump_revision(&mut self.revisions, pane);
        }
        Ok(outcome)
    }

    #[message]
    fn finish_close(
        &mut self,
        pane: signal_capsule_nexus::Pane,
        token: u64,
        external: capsule_nexus_core::ExternalResult<()>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        self.finish_reservation(&pane, token);
        let outcome = self.core.close(pane.clone(), external);
        if outcome == Ok(signal_capsule_nexus::Outcome::Done) {
            self.revisions.remove(&pane);
        } else if matches!(
            outcome,
            Ok(signal_capsule_nexus::Outcome::Uncertain) | Err(Unobserved::Unanswered)
        ) {
            bump_revision(&mut self.revisions, pane);
        }
        Ok(outcome)
    }

    /// Captures what a listing of the session is reconciled against.
    #[message]
    fn capture_listing(
        &mut self,
        session: signal_capsule_nexus::Session,
    ) -> Result<Captured, signal_capsule_nexus::Outcome> {
        let owned = self.core.owned_in_session(&session)?;
        let pending = self.core.pending_in_session(&session)?;
        let owners = owned
            .into_iter()
            .map(|owned| owned.owner)
            .chain(pending.iter().map(|creation| creation.principal.owner()))
            .collect();
        Ok((self.revisions.clone(), pending, owners))
    }

    /// Reconciles a listing and answers it with the panes within the
    /// caller's reach.
    #[message]
    fn finish_listing(
        &mut self,
        reach: capsule_nexus_core::Reach,
        session: signal_capsule_nexus::Session,
        captured: std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
        pending: Vec<capsule_nexus_core::generated::memory::PendingCreation>,
        adoption: Option<Adoption>,
        external: capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>>,
    ) -> Result<capsule_nexus_core::Completion, std::convert::Infallible> {
        let outcome = self.reconciled(session.clone(), captured, pending, adoption, external);
        Ok(match outcome {
            Ok(listed @ signal_capsule_nexus::Outcome::Listed(_)) => {
                match self.core.owned_in_session(&session) {
                    Ok(owned) => Ok(filter_listing(listed, &reach, &owned)),
                    Err(refusal) => Ok(refusal),
                }
            }
            other => other,
        })
    }

    /// Reconciles the session's own observation, which feeds its subscribers.
    #[message]
    fn finish_observation(
        &mut self,
        session: signal_capsule_nexus::Session,
        captured: std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
        pending: Vec<capsule_nexus_core::generated::memory::PendingCreation>,
        adoption: Option<Adoption>,
        external: capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>>,
    ) {
        let _ = self.reconciled(session, captured, pending, adoption, external);
    }

    /// Opens a stream on the session's Publisher, a new one made at the
    /// subscriber capacity the actor holds. The stream holds its place among
    /// the session's streams until it is dropped.
    #[message(ctx)]
    fn subscribe(
        &mut self,
        session: signal_capsule_nexus::Session,
        ctx: &mut kameo::message::Context<
            Self,
            Result<capsule_nexus_core::Subscription, signal_capsule_nexus::Outcome>,
        >,
    ) -> Result<capsule_nexus_core::Subscription, signal_capsule_nexus::Outcome> {
        use futures_util::StreamExt;
        let capacity = self.subscriber_capacity.ok_or_else(|| {
            signal_capsule_nexus::Outcome::StoreRefused(signal_capsule_nexus::StoreRefusal {
                matrix_refusal: signal_capsule_nexus::MatrixRefusal(signal_capsule_nexus::Message(
                    "subscriber capacity is not configured".into(),
                )),
                store_phase: signal_capsule_nexus::StorePhase::BeforeEmission,
            })
        })?;
        let capsule_nexus_core::Subscription { stream, feed } =
            self.core.subscribe(&session, capacity)?;
        let lease = StreamLease {
            capsule: ctx.actor_ref().clone(),
            session,
        };
        let frames =
            futures_util::stream::unfold((stream, lease), |(mut stream, lease)| async move {
                let frame = stream.next().await?;
                Some((frame, (stream, lease)))
            });
        let frames: std::pin::Pin<
            Box<
                dyn futures_util::Stream<
                        Item = signal::Frame<
                            signal_capsule_nexus::Panes,
                            signal_capsule_nexus::Known,
                        >,
                    > + Send,
            >,
        > = Box::pin(frames);
        Ok(capsule_nexus_core::Subscription {
            stream: signal::Stream::from(frames),
            feed,
        })
    }

    /// Holds the configured subscriber capacity for every Publisher made from
    /// now on, and moves every session's Publisher to it; each open stream
    /// follows it.
    #[message]
    fn resize_publishers(&mut self, capacity: nexus::Capacity) {
        self.subscriber_capacity = Some(capacity);
        self.core.resize(capacity);
    }

    /// One stream of the session was dropped.
    #[message]
    fn unsubscribe(&mut self, session: signal_capsule_nexus::Session) {
        self.core.unsubscribe(&session);
    }

    /// How many sessions have a Publisher.
    #[message]
    pub fn publication_count(&mut self) -> usize {
        self.core.publication_count()
    }
}

/// A stream's place among its session's streams, given back when the stream
/// is dropped, however its subscription ended.
struct StreamLease {
    capsule: kameo::actor::ActorRef<Capsule>,
    session: signal_capsule_nexus::Session,
}

impl Drop for StreamLease {
    fn drop(&mut self) {
        let _ = self
            .capsule
            .tell(Unsubscribe {
                session: self.session.clone(),
            })
            .try_send();
    }
}

/// The attempt an input makes, or for a Subscribe the session it opens on:
/// a subscription opens on the Publisher and changes nothing in Memory, so it
/// is no attempt.
fn operation(
    query: signal_capsule_nexus::Input,
) -> Result<capsule_nexus_core::generated::operation::Operation, signal_capsule_nexus::Session> {
    use capsule_nexus_core::generated::operation::{
        Operation, Pressing_Data, Prompting_Data, Starting_Data,
    };
    use signal_capsule_nexus::Input;
    Ok(match query {
        Input::Create(workspace) => Operation::Creating(workspace),
        Input::Start(start) => Operation::Starting(Starting_Data {
            pane: start.pane,
            command: start.command,
            label: start.label,
        }),
        Input::Prompt(prompt) => Operation::Prompting(Prompting_Data {
            pane: prompt.pane,
            text: prompt.text,
        }),
        Input::Press(press) => Operation::Pressing(Pressing_Data {
            pane: press.pane,
            keys: press.keys,
        }),
        Input::Close(pane) => Operation::Closing(pane),
        Input::List(session) => Operation::Listing(session),
        Input::Subscribe(session) => return Err(session),
    })
}

/// An actor step that can refuse: its refusal, or Uncertain when the actor
/// that owns the state is gone.
fn settled<T, M>(
    asked: Result<T, kameo::error::SendError<M, signal_capsule_nexus::Outcome>>,
) -> Result<T, signal_capsule_nexus::Outcome> {
    asked.map_err(|error| match error {
        kameo::error::SendError::HandlerError(outcome) => outcome,
        _ => signal_capsule_nexus::Outcome::Uncertain,
    })
}

/// An actor step that ends an attempt: its completion, or Uncertain when the
/// actor that owns the state is gone.
fn concluded<M>(
    asked: Result<
        capsule_nexus_core::Completion,
        kameo::error::SendError<M, std::convert::Infallible>,
    >,
) -> capsule_nexus_core::Completion {
    asked.unwrap_or(Ok(signal_capsule_nexus::Outcome::Uncertain))
}

/// The ordinary output that carries the outcome of an attempt.
fn answering(
    attempt: &capsule_nexus_core::generated::operation::Operation,
) -> fn(signal_capsule_nexus::Outcome) -> signal_capsule_nexus::Output {
    use capsule_nexus_core::generated::operation::Operation;
    use signal_capsule_nexus::Output;
    match attempt {
        Operation::Creating(_) => Output::Created,
        Operation::Starting(_) => Output::Started,
        Operation::Prompting(_) => Output::Prompted,
        Operation::Pressing(_) => Output::Pressed,
        Operation::Closing(_) => Output::Closed,
        Operation::Listing(_) => Output::Listed,
    }
}

impl Dispatcher {
    /// A dispatcher whose actor runs on `runtime`.
    pub fn new(
        paths: &SocketPaths,
        configuration: Arc<ConfigurationStore>,
        instance_id: signal_capsule_nexus::InstanceId,
        runtime: tokio::runtime::Handle,
    ) -> Self {
        use kameo::actor::Spawn;
        let capsule = {
            let _entered = runtime.enter();
            Capsule::spawn_with_mailbox(Capsule::new(instance_id), kameo::mailbox::unbounded())
        };
        configuration.hold_publishers_in(capsule.clone());
        Self {
            capsule,
            emitter: Arc::new(SocketEmitter {
                lane: EmissionLane::from(paths.translator.clone()),
            }),
            configuration,
            runtime,
        }
    }

    /// Attempts one input of the ordinary surface as `principal` and answers
    /// it: once, or for a Subscribe with the stream of the session's panes.
    pub fn dispatch_as(
        &self,
        principal: shared_translator::Principal,
        query: signal_capsule_nexus::Input,
        configuration: Arc<ReadyCoreConfiguration>,
    ) -> signal_capsule_nexus::Answer {
        match operation(query) {
            Ok(attempt) => {
                signal_capsule_nexus::Answer::Once(self.owned(principal, attempt, configuration))
            }
            Err(session) => self.observing(session),
        }
    }

    /// Attempts an operation of the ordinary surface for the owner
    /// `principal` is, and answers it under the operation's name.
    fn owned(
        &self,
        principal: shared_translator::Principal,
        attempt: capsule_nexus_core::generated::operation::Operation,
        configuration: Arc<ReadyCoreConfiguration>,
    ) -> signal_capsule_nexus::Output {
        let answered = answering(&attempt);
        self.attempt(Actor::Owner(principal), attempt, configuration)
            .map_or_else(signal_capsule_nexus::Output::Unobserved, answered)
    }

    /// A Subscribe of the ordinary surface: the stream of the session's
    /// panes, or why it did not open.
    fn observing(&self, session: signal_capsule_nexus::Session) -> signal_capsule_nexus::Answer {
        use signal_capsule_nexus::{Answer, Output};
        self.open_subscription(session).map_or_else(
            |outcome| Answer::Once(Output::SubscribeRefused(outcome)),
            Answer::Subscribed,
        )
    }

    /// Attempts one operation as `actor`: on a pane within its reach, and a
    /// pane it creates recorded under its principal. Each step on the state
    /// is one message to the actor; the herdr calls run between them, on
    /// this thread, which is not the runtime's. The completion is the
    /// operation's outcome, or the emission unobserved.
    fn attempt(
        &self,
        actor: Actor,
        attempt: capsule_nexus_core::generated::operation::Operation,
        configuration: Arc<ReadyCoreConfiguration>,
    ) -> capsule_nexus_core::Completion {
        use capsule_nexus_core::generated::operation::Operation;
        use emission_capsule_nexus::{
            AgentPrompt_Data, AgentStart_Data, Herdr, Keys_Data, Verb, WorkspaceCreate_Data,
        };
        let reach = actor.reach();
        match attempt {
            Operation::Creating(workspace) => {
                let creation_id = match settled(
                    self.capsule
                        .ask(PrepareCreation {
                            principal: actor.principal(),
                            workspace: workspace.clone(),
                        })
                        .blocking_send(),
                ) {
                    Ok(creation_id) => creation_id,
                    Err(outcome) => return Ok(outcome),
                };
                let external = self.execute(
                    &configuration,
                    Herdr {
                        session: workspace.session.clone(),
                        verb: Verb::WorkspaceCreate(WorkspaceCreate_Data {
                            creation_id: creation_id.clone(),
                            root: workspace.root.clone(),
                            variable_vector: workspace.variable_vector.clone(),
                        }),
                    },
                );
                concluded(
                    self.capsule
                        .ask(FinishCreation {
                            creation_id,
                            external: external.created(),
                        })
                        .blocking_send(),
                )
            }
            Operation::Starting(start) => {
                let token = match self.reserve(&reach, &start.pane) {
                    Ok(token) => token,
                    Err(outcome) => return Ok(outcome),
                };
                let command = start.command.clone();
                let external = self.execute(
                    &configuration,
                    Herdr {
                        session: start.pane.session.clone(),
                        verb: Verb::AgentStart(AgentStart_Data {
                            pane_id: start.pane.pane_id.clone(),
                            command: start.command,
                            timeout: emission_capsule_nexus::Timeout(
                                i64::try_from(configuration.start_timeout.as_millis())
                                    .expect("validated i64 millisecond timeout"),
                            ),
                        }),
                    },
                );
                concluded(
                    self.capsule
                        .ask(FinishStart {
                            pane: start.pane,
                            token,
                            command,
                            label: start.label,
                            external: external.started(),
                        })
                        .blocking_send(),
                )
            }
            Operation::Prompting(prompt) => {
                let token = match self.reserve(&reach, &prompt.pane) {
                    Ok(token) => token,
                    Err(outcome) => return Ok(outcome),
                };
                let text = prompt.text.clone();
                let external = self.execute(
                    &configuration,
                    Herdr {
                        session: prompt.pane.session.clone(),
                        verb: Verb::AgentPrompt(AgentPrompt_Data {
                            pane_id: prompt.pane.pane_id.clone(),
                            text: prompt.text,
                        }),
                    },
                );
                concluded(
                    self.capsule
                        .ask(FinishPrompt {
                            pane: prompt.pane,
                            token,
                            text,
                            external: external.done(),
                        })
                        .blocking_send(),
                )
            }
            Operation::Pressing(press) => {
                let token = match self.reserve(&reach, &press.pane) {
                    Ok(token) => token,
                    Err(outcome) => return Ok(outcome),
                };
                let keys = press.keys.clone();
                let external = self.execute(
                    &configuration,
                    Herdr {
                        session: press.pane.session.clone(),
                        verb: Verb::Keys(Keys_Data {
                            pane_id: press.pane.pane_id.clone(),
                            keys: press.keys,
                        }),
                    },
                );
                concluded(
                    self.capsule
                        .ask(FinishPress {
                            pane: press.pane,
                            token,
                            keys,
                            external: external.done(),
                        })
                        .blocking_send(),
                )
            }
            Operation::Closing(pane) => {
                let token = match self.reserve(&reach, &pane) {
                    Ok(token) => token,
                    Err(outcome) => return Ok(outcome),
                };
                let external = self.execute(
                    &configuration,
                    Herdr {
                        session: pane.session.clone(),
                        verb: Verb::PaneClose(pane.pane_id.clone()),
                    },
                );
                concluded(
                    self.capsule
                        .ask(FinishClose {
                            pane,
                            token,
                            external: external.closed(),
                        })
                        .blocking_send(),
                )
            }
            Operation::Listing(session) => {
                let (captured, pending, owners) = match settled(
                    self.capsule
                        .ask(CaptureListing {
                            session: session.clone(),
                        })
                        .blocking_send(),
                ) {
                    Ok(captured) => captured,
                    Err(outcome) => return Ok(outcome),
                };
                if !owners.iter().any(|owner| reach.holds(owner)) {
                    return Ok(signal_capsule_nexus::Outcome::Listed(Vec::new()));
                }
                let (adoption, external) = self.observed(&configuration, &session, &pending);
                concluded(
                    self.capsule
                        .ask(FinishListing {
                            reach,
                            session,
                            captured,
                            pending,
                            adoption,
                            external,
                        })
                        .blocking_send(),
                )
            }
        }
    }

    /// Opens a stream on the session's Publisher, whoever asks and on
    /// either surface: observing is open. The stream that makes the
    /// Publisher starts the session's feed, which lives as long as the
    /// Publisher.
    fn open_subscription(
        &self,
        session: signal_capsule_nexus::Session,
    ) -> Result<
        signal::Stream<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>,
        signal_capsule_nexus::Outcome,
    > {
        let subscription = settled(
            self.capsule
                .ask(Subscribe {
                    session: session.clone(),
                })
                .blocking_send(),
        )?;
        if let Some(ended) = subscription.feed {
            self.runtime.spawn(self.clone().feed(session, ended));
        }
        Ok(subscription.stream)
    }

    /// The session's feed: one observation of the session every polling
    /// interval, reconciled into Memory, whose changes the Publisher hands
    /// to the subscribers, until the Publisher is dropped.
    async fn feed(
        self,
        session: signal_capsule_nexus::Session,
        mut ended: tokio::sync::oneshot::Receiver<()>,
    ) {
        loop {
            let Some(configuration) = self.configuration.snapshot() else {
                return;
            };
            tokio::select! {
                biased;
                _ = &mut ended => return,
                () = tokio::time::sleep(configuration.polling) => {}
            }
            let observing = self.clone();
            let observed = session.clone();
            if tokio::task::spawn_blocking(move || observing.observe(observed, configuration))
                .await
                .is_err()
            {
                return;
            }
        }
    }

    /// Observes the whole session, whoever owns its panes, and reconciles
    /// the observation into Memory. A session with nothing owned or pending
    /// is not observed.
    fn observe(
        &self,
        session: signal_capsule_nexus::Session,
        configuration: Arc<ReadyCoreConfiguration>,
    ) {
        let Ok((captured, pending, owners)) = settled(
            self.capsule
                .ask(CaptureListing {
                    session: session.clone(),
                })
                .blocking_send(),
        ) else {
            return;
        };
        if owners.is_empty() {
            return;
        }
        let (adoption, external) = self.observed(&configuration, &session, &pending);
        let _ = self
            .capsule
            .ask(FinishObservation {
                session,
                captured,
                pending,
                adoption,
                external,
            })
            .blocking_send();
    }

    /// The herdr calls a listing makes: the panes, then the agents, and the
    /// workspaces while a creation is pending.
    fn observed(
        &self,
        configuration: &ReadyCoreConfiguration,
        session: &signal_capsule_nexus::Session,
        pending: &[capsule_nexus_core::generated::memory::PendingCreation],
    ) -> (
        Option<Adoption>,
        capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>>,
    ) {
        use emission_capsule_nexus::{Herdr, Verb};
        let panes = self.execute(
            configuration,
            Herdr {
                session: session.clone(),
                verb: Verb::PaneList,
            },
        );
        let (panes, external) = match panes.panes() {
            Ok(panes) => {
                let agents = self.execute(
                    configuration,
                    Herdr {
                        session: session.clone(),
                        verb: Verb::AgentList,
                    },
                );
                let external = join_listings(panes.clone(), agents.agents());
                (Some(panes), external)
            }
            Err(result) => (None, result),
        };
        // Workspace labels are evidence for adoption only, not for the listing.
        let workspaces = (!pending.is_empty())
            .then(|| {
                self.execute(
                    configuration,
                    Herdr {
                        session: session.clone(),
                        verb: Verb::WorkspaceList,
                    },
                )
                .workspaces()
                .ok()
            })
            .flatten();
        (panes.zip(workspaces), external)
    }

    pub fn peer_grant_is_current(
        &self,
        caller: &shared_translator::Caller,
        peer_id: &shared_translator::PeerId,
        generation: u64,
    ) -> bool {
        self.configuration
            .peer_grant_is_current(caller, peer_id, generation)
    }

    fn reserve(
        &self,
        reach: &capsule_nexus_core::Reach,
        pane: &signal_capsule_nexus::Pane,
    ) -> Result<u64, signal_capsule_nexus::Outcome> {
        settled(
            self.capsule
                .ask(Reserve {
                    reach: reach.clone(),
                    pane: pane.clone(),
                })
                .blocking_send(),
        )
    }

    fn execute(
        &self,
        configuration: &ReadyCoreConfiguration,
        herdr: emission_capsule_nexus::Herdr,
    ) -> EmissionResult {
        self.emitter.emit(configuration, herdr)
    }
}

impl ExternalEmitter for SocketEmitter {
    fn emit(
        &self,
        configuration: &ReadyCoreConfiguration,
        herdr: emission_capsule_nexus::Herdr,
    ) -> EmissionResult {
        let emitted = self.lane.emit::<_, emission_capsule_nexus::Outcome>(
            &emission_capsule_nexus::Emission::HerdrCall(configuration.bind(herdr)),
            configuration.transport_timeout,
            configuration.frame_capacity_bytes,
        );
        emitted.map(|emission_capsule_nexus::Outcome::ExternalOutcome(observed)| observed)
    }
}

fn bump_revision(
    revisions: &mut std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
    pane: signal_capsule_nexus::Pane,
) {
    let next = revisions
        .get(&pane)
        .copied()
        .unwrap_or(0)
        .wrapping_add(1)
        .max(1);
    revisions.insert(pane, next);
}

fn protect_newer_state(
    state: &Capsule,
    session: &signal_capsule_nexus::Session,
    captured: &std::collections::HashMap<signal_capsule_nexus::Pane, u64>,
) -> capsule_nexus_core::Protected {
    let Ok(owned) = state.core.owned_in_session(session) else {
        return capsule_nexus_core::Protected::default();
    };
    capsule_nexus_core::Protected(
        owned
            .into_iter()
            .filter(|current| {
                captured.get(&current.pane) != state.revisions.get(&current.pane)
                    || state.reserved.contains_key(&current.pane)
            })
            .map(|current| current.pane)
            .collect(),
    )
}

/// A listing as its caller sees it: only the panes whose recorded owner is
/// within the caller's reach.
fn filter_listing(
    outcome: signal_capsule_nexus::Outcome,
    reach: &capsule_nexus_core::Reach,
    owned: &[capsule_nexus_core::generated::memory::OwnedPane],
) -> signal_capsule_nexus::Outcome {
    match outcome {
        signal_capsule_nexus::Outcome::Listed(mut known) => {
            known.retain(|item| {
                owned
                    .iter()
                    .any(|record| record.pane == item.pane && reach.holds(&record.owner))
            });
            signal_capsule_nexus::Outcome::Listed(known)
        }
        other => other,
    }
}

fn adopt_pending_creations(
    state: &mut Capsule,
    pending: &[capsule_nexus_core::generated::memory::PendingCreation],
    panes: &[emission_capsule_nexus::PaneListing],
    workspaces: &[emission_capsule_nexus::WorkspaceListing],
) {
    for creation in pending {
        let matching_workspaces: Vec<_> = workspaces
            .iter()
            .filter(|workspace| {
                emission_capsule_nexus::managed_creation_id(&workspace.workspace_label).as_ref()
                    == Some(&creation.creation_id)
            })
            .collect();
        if matching_workspaces.len() != 1 {
            continue;
        }
        let matching_panes: Vec<_> = panes
            .iter()
            .filter(|pane| pane.workspace_id == matching_workspaces[0].workspace_id)
            .collect();
        if matching_panes.len() != 1 {
            continue;
        }
        let pane = matching_panes[0].pane.clone();
        if matches!(
            state.core.create(
                creation.creation_id.clone(),
                capsule_nexus_core::ExternalResult::Succeeded(pane.clone()),
            ),
            Ok(signal_capsule_nexus::Outcome::Created(_))
        ) {
            state.revisions.insert(pane, 1);
        }
    }
}

fn join_listings(
    panes: Vec<emission_capsule_nexus::PaneListing>,
    agents: Result<
        Vec<emission_capsule_nexus::AgentListing>,
        capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>>,
    >,
) -> capsule_nexus_core::ExternalResult<Vec<emission_capsule_nexus::PaneObservation>> {
    use std::collections::{HashMap, HashSet};
    let agents = match agents {
        Ok(agents) => agents,
        Err(result) => return result,
    };
    let mut pane_ids = HashSet::new();
    let panes_by_id: HashMap<_, _> = panes
        .iter()
        .filter_map(|pane| {
            pane_ids
                .insert(pane.pane.clone())
                .then_some((pane.pane.clone(), pane))
        })
        .collect();
    if panes_by_id.len() != panes.len() {
        return capsule_nexus_core::ExternalResult::Uncertain;
    }
    let mut agents_by_id = HashMap::new();
    for agent in agents {
        let Some(pane) = panes_by_id.get(&agent.pane) else {
            return capsule_nexus_core::ExternalResult::Uncertain;
        };
        if agent.terminal_id.0 != pane.terminal_id.0
            || agent.workspace_id.0 != pane.workspace_id.0
            || agent.tab_id.0 != pane.tab_id.0
            || agents_by_id.insert(agent.pane.clone(), agent).is_some()
        {
            return capsule_nexus_core::ExternalResult::Uncertain;
        }
    }
    capsule_nexus_core::ExternalResult::Succeeded(
        panes
            .into_iter()
            .map(|pane| emission_capsule_nexus::PaneObservation {
                state: agents_by_id
                    .remove(&pane.pane)
                    .map_or(signal_capsule_nexus::State::Open, |agent| agent.state),
                pane: pane.pane,
            })
            .collect(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyCoreConfiguration {
    /// The herdr every emission calls.
    pub herdr: translator_contract::Program,
    /// How long one herdr call may run, a start apart.
    pub call_timeout: Duration,
    /// The bytes of output kept of one herdr call.
    pub output_limit: translator_contract::OutputLimit,
    pub polling: Duration,
    pub start_timeout: Duration,
    pub frame_capacity_bytes: usize,
    pub transport_timeout: Duration,
}

/// Bind execution policy once, as the value crosses the emission socket.
pub trait BindingHerdr {
    fn bind(&self, herdr: emission_capsule_nexus::Herdr) -> emission_capsule_nexus::HerdrCall;
}

impl BindingHerdr for ReadyCoreConfiguration {
    fn bind(&self, herdr: emission_capsule_nexus::Herdr) -> emission_capsule_nexus::HerdrCall {
        let milliseconds = match &herdr.verb {
            // The process deadline and the backend argument have one source.
            emission_capsule_nexus::Verb::AgentStart(start) => start.timeout.0,
            _ => i64::try_from(self.call_timeout.as_millis())
                .expect("validated i64 millisecond timeout"),
        };
        emission_capsule_nexus::HerdrCall {
            program: self.herdr.clone(),
            bounds: translator_contract::Bounds {
                timeout: translator_contract::Timeout(milliseconds),
                output_limit: self.output_limit,
            },
            herdr,
        }
    }
}

#[derive(Clone, Default)]
struct PartialConfiguration {
    text_budget: Option<meta_signal_capsule_nexus::BudgetValue>,
    herdr: Option<translator_contract::Program>,
    call_timeout: Option<Duration>,
    output_limit: Option<translator_contract::OutputLimit>,
    polling: Option<Duration>,
    start_timeout: Option<Duration>,
    frame_capacity_bytes: Option<usize>,
    transport_timeout: Option<Duration>,
    subscriber_capacity: Option<usize>,
}

#[derive(Default)]
pub struct ConfigurationStore {
    configuration_transaction: std::sync::Mutex<()>,
    partial: RwLock<PartialConfiguration>,
    current: RwLock<Option<Arc<ReadyCoreConfiguration>>>,
    peers: std::sync::Mutex<std::collections::HashMap<shared_translator::PeerId, BoundPeer>>,
    next_peer_generation: std::sync::atomic::AtomicU64,
    /// The actor that holds every session's Publisher, told each subscriber
    /// capacity configured.
    capsule: std::sync::OnceLock<kameo::actor::ActorRef<Capsule>>,
}

struct BoundPeer {
    live: shared_translator::unix::LivePeer,
    generation: u64,
}

impl BoundPeer {
    fn matches(&self, caller: &shared_translator::Caller) -> bool {
        self.live.matches_caller(caller)
    }
}

impl ConfigurationStore {
    fn peer_for(
        &self,
        caller: &shared_translator::Caller,
    ) -> Option<(shared_translator::PeerId, u64)> {
        let peers = self.peers.lock().unwrap_or_else(|p| p.into_inner());
        peers.iter().find_map(|(peer_id, peer)| {
            if peer.live.identity.user_id != caller.user_id
                || peer.live.identity.process_id != caller.process_id
            {
                return None;
            }
            peer.matches(caller)
                .then(|| (peer_id.clone(), peer.generation))
        })
    }

    fn peer_grant_is_current(
        &self,
        caller: &shared_translator::Caller,
        peer_id: &shared_translator::PeerId,
        generation: u64,
    ) -> bool {
        self.peers
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(peer_id)
            .is_some_and(|peer| peer.generation == generation && peer.matches(caller))
    }

    pub fn configure(
        &self,
        setting: meta_signal_capsule_nexus::Set,
        bind_public: impl FnOnce() -> Result<(), meta_signal_capsule_nexus::BootstrapRefusal>,
    ) -> core_meta_capsule_nexus::Output {
        use core_meta_capsule_nexus::Output;
        use meta_signal_capsule_nexus::{
            ConfigurationRefusal, Invalid_Data, Keeper, Message, SettingName,
        };
        let _transaction = self
            .configuration_transaction
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if matches!(
            setting,
            meta_signal_capsule_nexus::Set::Peer(_) | meta_signal_capsule_nexus::Set::RemovePeer(_)
        ) {
            return self.configure_peer(setting);
        }
        let mut candidate = self
            .partial
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        let applied = setting.clone();
        let (name, valid) = match setting {
            meta_signal_capsule_nexus::Set::HerdrPath(value) => (
                SettingName::HerdrPath,
                std::path::Path::new(&value.0)
                    .is_absolute()
                    .then(|| {
                        candidate.herdr = Some(translator_contract::Program(value.0));
                    })
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::CallTimeout(value) => (
                SettingName::CallTimeout,
                checked_duration(value.0)
                    .map(|value| candidate.call_timeout = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::OutputLimit(value) => (
                SettingName::OutputLimit,
                usize::try_from(value.0)
                    .ok()
                    .filter(|limit| *limit > 0)
                    .map(|_| {
                        candidate.output_limit = Some(translator_contract::OutputLimit(value.0));
                    })
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::TextBudget(value) => (
                SettingName::TextBudget,
                translator_serving::ValidTextBudget::try_from(&translator_serving::TextLimits {
                    node_limit: translator_serving::NodeLimit(value.node_limit.0),
                    depth_limit: translator_serving::DepthLimit(value.depth_limit.0),
                })
                .map(|_| candidate.text_budget = Some(value))
                .is_ok(),
            ),
            meta_signal_capsule_nexus::Set::StartTimeout(value) => (
                SettingName::StartTimeout,
                checked_duration(value.0)
                    .map(|value| candidate.start_timeout = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::Polling(value) => (
                SettingName::Polling,
                checked_duration(value.0)
                    .map(|value| candidate.polling = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::FrameCapacity(value) => (
                SettingName::FrameCapacity,
                usize::try_from(value.0)
                    .ok()
                    .filter(|value| {
                        (capsule_nexus_wire::frame::HEADER_BYTES..=signal::MAXIMUM_SIGNAL_BYTES)
                            .contains(value)
                    })
                    .map(|value| candidate.frame_capacity_bytes = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::TransportTimeout(value) => (
                SettingName::TransportTimeout,
                checked_duration(value.0)
                    .map(|value| candidate.transport_timeout = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::SubscriberCapacity(value) => (
                SettingName::SubscriberCapacity,
                usize::try_from(value)
                    .ok()
                    .filter(|value| *value > 0)
                    .map(|value| candidate.subscriber_capacity = Some(value))
                    .is_some(),
            ),
            meta_signal_capsule_nexus::Set::Peer(_)
            | meta_signal_capsule_nexus::Set::RemovePeer(_) => (SettingName::Peer, false),
        };
        if !valid {
            return Output::ConfigureRefused(ConfigurationRefusal::Invalid(Invalid_Data {
                keeper: Keeper::Nexus,
                setting_name: name,
                message: Message("invalid setting value".into()),
            }));
        }
        let readiness = readiness(&candidate);
        let validated = match (
            &candidate.herdr,
            &candidate.call_timeout,
            &candidate.output_limit,
            &candidate.polling,
            &candidate.start_timeout,
            &candidate.frame_capacity_bytes,
            &candidate.transport_timeout,
            &candidate.subscriber_capacity,
        ) {
            (
                Some(herdr),
                Some(call_timeout),
                Some(output_limit),
                Some(polling),
                Some(start_timeout),
                Some(frame_capacity_bytes),
                Some(transport_timeout),
                Some(_),
            ) => Some(ReadyCoreConfiguration {
                herdr: herdr.clone(),
                call_timeout: *call_timeout,
                output_limit: *output_limit,
                polling: *polling,
                start_timeout: *start_timeout,
                frame_capacity_bytes: *frame_capacity_bytes,
                transport_timeout: *transport_timeout,
            }),
            _ => None,
        };
        if validated.is_some()
            && self
                .current
                .read()
                .unwrap_or_else(|p| p.into_inner())
                .is_none()
        {
            if let Err(refusal) = bind_public() {
                return Output::ConfigureRefused(ConfigurationRefusal::Unavailable(refusal));
            }
        }
        *self.partial.write().unwrap_or_else(|p| p.into_inner()) = candidate;
        if let Some(validated) = validated {
            *self.current.write().unwrap_or_else(|p| p.into_inner()) = Some(Arc::new(validated));
        }
        if let meta_signal_capsule_nexus::Set::SubscriberCapacity(capacity) = &applied {
            self.resize_publishers(nexus::Capacity(*capacity));
        }
        Output::Configured(core_meta_capsule_nexus::Configured_Data {
            set: applied,
            keeper: Keeper::Nexus,
            readiness,
        })
    }

    fn configure_peer(
        &self,
        setting: meta_signal_capsule_nexus::Set,
    ) -> core_meta_capsule_nexus::Output {
        use core_meta_capsule_nexus::Output;
        use meta_signal_capsule_nexus::{ConfigurationRefusal, Readiness};
        let applied = setting.clone();
        match setting {
            meta_signal_capsule_nexus::Set::Peer(binding) => {
                let caller = shared_translator::Caller {
                    user_id: binding.peer_identity.user_id,
                    process_id: binding.peer_identity.process_id,
                };
                let live = match shared_translator::unix::LivePeer::capture(binding.peer_identity) {
                    Ok(live) => live,
                    Err(error) => {
                        return Output::ConfigureRefused(invalid_peer(&format!(
                            "peer process is unavailable: {error}"
                        )));
                    }
                };
                let mut peers = self.peers.lock().unwrap_or_else(|p| p.into_inner());
                if peers
                    .iter()
                    .any(|(peer_id, peer)| peer_id != &binding.peer_id && peer.matches(&caller))
                {
                    return Output::ConfigureRefused(invalid_peer(
                        "peer process identity is already bound to another peer",
                    ));
                }
                let generation = self
                    .next_peer_generation
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    .wrapping_add(1);
                peers.insert(binding.peer_id, BoundPeer { live, generation });
            }
            meta_signal_capsule_nexus::Set::RemovePeer(peer_id) => {
                let mut peers = self.peers.lock().unwrap_or_else(|p| p.into_inner());
                if peers.remove(&peer_id).is_none() {
                    return Output::ConfigureRefused(ConfigurationRefusal::UnknownPeer(peer_id));
                }
            }
            _ => {
                return Output::ConfigureRefused(ConfigurationRefusal::Invalid(
                    meta_signal_capsule_nexus::Invalid_Data {
                        keeper: meta_signal_capsule_nexus::Keeper::Nexus,
                        setting_name: meta_signal_capsule_nexus::SettingName::Peer,
                        message: meta_signal_capsule_nexus::Message(
                            "a non-peer setting reached peer configuration".into(),
                        ),
                    },
                ))
            }
        }
        let ready = self.current.read().unwrap_or_else(|p| p.into_inner());
        Output::Configured(core_meta_capsule_nexus::Configured_Data {
            set: applied,
            keeper: meta_signal_capsule_nexus::Keeper::Nexus,
            readiness: if ready.is_some() {
                Readiness::Ready
            } else {
                readiness(&self.partial.read().unwrap_or_else(|p| p.into_inner()))
            },
        })
    }

    /// Tells the actor that holds the Publishers each subscriber capacity
    /// configured from now on, and the capacity configured before it.
    fn hold_publishers_in(&self, capsule: kameo::actor::ActorRef<Capsule>) {
        let _transaction = self
            .configuration_transaction
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let configured = self
            .partial
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .subscriber_capacity;
        if self.capsule.set(capsule).is_ok() {
            if let Some(capacity) = configured {
                self.resize_publishers(nexus::Capacity(
                    i64::try_from(capacity).expect("validated i64 subscriber capacity"),
                ));
            }
        }
    }

    /// Moves every session's Publisher to the capacity, in the actor's turn.
    /// An actor that is gone holds no Publisher to move.
    fn resize_publishers(&self, capacity: nexus::Capacity) {
        if let Some(capsule) = self.capsule.get() {
            let _ = capsule.tell(ResizePublishers { capacity }).try_send();
        }
    }

    pub fn snapshot(&self) -> Option<Arc<ReadyCoreConfiguration>> {
        self.current
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

fn readiness(candidate: &PartialConfiguration) -> meta_signal_capsule_nexus::Readiness {
    use meta_signal_capsule_nexus::{Readiness, SettingName};
    let mut awaiting = Vec::new();
    if candidate.herdr.is_none() {
        awaiting.push(SettingName::HerdrPath);
    }
    if candidate.call_timeout.is_none() {
        awaiting.push(SettingName::CallTimeout);
    }
    if candidate.output_limit.is_none() {
        awaiting.push(SettingName::OutputLimit);
    }
    if candidate.start_timeout.is_none() {
        awaiting.push(SettingName::StartTimeout);
    }
    if candidate.polling.is_none() {
        awaiting.push(SettingName::Polling);
    }
    if candidate.frame_capacity_bytes.is_none() {
        awaiting.push(SettingName::FrameCapacity);
    }
    if candidate.transport_timeout.is_none() {
        awaiting.push(SettingName::TransportTimeout);
    }
    if candidate.subscriber_capacity.is_none() {
        awaiting.push(SettingName::SubscriberCapacity);
    }
    if awaiting.is_empty() {
        Readiness::Ready
    } else {
        Readiness::Awaiting(awaiting)
    }
}

fn checked_duration(milliseconds: i64) -> Option<Duration> {
    let duration = Duration::from_millis(u64::try_from(milliseconds).ok()?);
    if duration.is_zero() || Instant::now().checked_add(duration).is_none() {
        None
    } else {
        Some(duration)
    }
}

fn invalid_peer(message: &str) -> meta_signal_capsule_nexus::ConfigurationRefusal {
    meta_signal_capsule_nexus::ConfigurationRefusal::Invalid(
        meta_signal_capsule_nexus::Invalid_Data {
            keeper: meta_signal_capsule_nexus::Keeper::Nexus,
            setting_name: meta_signal_capsule_nexus::SettingName::Peer,
            message: meta_signal_capsule_nexus::Message(message.into()),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    trait AnsweredForTest {
        fn answered(self) -> Option<signal_capsule_nexus::Output>;
    }

    impl AnsweredForTest for signal_capsule_nexus::Answer {
        fn answered(self) -> Option<signal_capsule_nexus::Output> {
            match self {
                Self::Once(response) => Some(response),
                Self::Subscribed(_) => None,
            }
        }
    }

    /// The runtime every test's actor, connections and feeds run on.
    fn test_runtime() -> &'static tokio::runtime::Runtime {
        static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
        RUNTIME.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("test runtime")
        })
    }

    fn login() -> shared_translator::Principal {
        shared_translator::Principal::Login(shared_translator::UserId(i64::from(
            nix::unistd::getuid().as_raw(),
        )))
    }

    trait DispatcherForTest {
        fn with_emitter(paths: &SocketPaths, emitter: Arc<dyn ExternalEmitter>) -> Dispatcher;
        fn dispatch(
            &self,
            query: signal_capsule_nexus::Input,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> signal_capsule_nexus::Output;
        fn subscription_source_count(&self) -> usize;
        fn subscribe(
            &self,
            session: signal_capsule_nexus::Session,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> std::os::unix::net::UnixStream;
        fn subscribe_as(
            &self,
            authority: PublicAuthority,
            user_id: shared_translator::UserId,
            session: signal_capsule_nexus::Session,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> std::os::unix::net::UnixStream;
    }

    impl DispatcherForTest for Dispatcher {
        /// The shipped constructor, given a configuration with short timings.
        fn with_emitter(paths: &SocketPaths, emitter: Arc<dyn ExternalEmitter>) -> Dispatcher {
            let configuration = Arc::new(ConfigurationStore::default());
            *configuration.current.write().expect("configuration") = Some(test_configuration());
            let mut dispatcher = Dispatcher::new(
                paths,
                configuration,
                signal_capsule_nexus::InstanceId("test-instance".into()),
                test_runtime().handle().clone(),
            );
            dispatcher.emitter = emitter;
            assert!(matches!(
                dispatcher.configuration.configure(
                    meta_signal_capsule_nexus::Set::SubscriberCapacity(8),
                    || Ok(())
                ),
                core_meta_capsule_nexus::Output::Configured(_)
            ));
            dispatcher
        }

        fn dispatch(
            &self,
            query: signal_capsule_nexus::Input,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> signal_capsule_nexus::Output {
            self.dispatch_as(login(), query, configuration)
                .answered()
                .expect("test helper received a streaming subscription")
        }

        fn subscription_source_count(&self) -> usize {
            self.capsule
                .ask(PublicationCount)
                .blocking_send()
                .expect("the actor answers")
        }

        /// A greeted connection whose first exchange is a Subscribe from the
        /// login, served as the public socket serves it; the client end, with
        /// the greeting read.
        fn subscribe(
            &self,
            session: signal_capsule_nexus::Session,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> std::os::unix::net::UnixStream {
            self.subscribe_as(
                PublicAuthority::Translator,
                shared_translator::UserId(i64::from(nix::unistd::getuid().as_raw())),
                session,
                configuration,
            )
        }

        /// A Subscribe whose Call names `user_id`, on a connection served under
        /// `authority`.
        fn subscribe_as(
            &self,
            authority: PublicAuthority,
            user_id: shared_translator::UserId,
            session: signal_capsule_nexus::Session,
            configuration: Arc<ReadyCoreConfiguration>,
        ) -> std::os::unix::net::UnixStream {
            use capsule_nexus_wire::public_call::{Call_Data, Input, Output};
            use nexus_querying::{Patience, Querying, QueryingConnection};
            let (server, client) = std::os::unix::net::UnixStream::pair().expect("pair");
            let caller = capsule_nexus_wire::frame::peer_caller(&client).expect("caller");
            test_runtime().spawn(PublicConnection::serve(
                server,
                authority,
                self.clone(),
                configuration,
            ));
            let mut querying = QueryingConnection::<Input, Output>::greeted(
                client.try_clone().expect("clone"),
                Patience::Progress(Duration::from_millis(500)),
                signal::FrameCapacity::from(4096),
            )
            .expect("greeted");
            querying
                .open(Input::Call(Call_Data {
                    caller: shared_translator::Caller { user_id, ..caller },
                    public_input: capsule_nexus_wire::public_payload::Input(
                        signal_capsule_nexus::Input::Subscribe(session),
                    ),
                }))
                .expect("subscribe");
            client
        }
    }

    struct CountingEmitter(std::sync::atomic::AtomicUsize);

    impl ExternalEmitter for CountingEmitter {
        fn emit(
            &self,
            _configuration: &ReadyCoreConfiguration,
            _herdr: emission_capsule_nexus::Herdr,
        ) -> EmissionResult {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(emission_capsule_nexus::ExternalOutcome::Uncertain)
        }
    }

    fn test_paths() -> SocketPaths {
        SocketPaths::from(&shared_translator::placement::Place {
            place_name: shared_translator::placement::PlaceName("herdr-test".into()),
            runtime: shared_translator::placement::Runtime("/tmp/herdr-test".into()),
            state: shared_translator::placement::State("/tmp/herdr-test".into()),
        })
    }

    fn test_configuration() -> Arc<ReadyCoreConfiguration> {
        Arc::new(ReadyCoreConfiguration {
            herdr: translator_contract::Program("/test/herdr".into()),
            call_timeout: Duration::from_millis(15),
            output_limit: translator_contract::OutputLimit(4096),
            polling: Duration::from_millis(10),
            start_timeout: Duration::from_millis(20),
            frame_capacity_bytes: 4096,
            transport_timeout: Duration::from_millis(30),
        })
    }

    #[test]
    fn an_emission_carries_the_herdr_and_the_bounds_the_nexus_keeps() {
        use emission_capsule_nexus::{AgentStart_Data, Timeout, Verb};
        let configuration = test_configuration();
        let listed = configuration.bind(emission_capsule_nexus::Herdr {
            session: signal_capsule_nexus::Session("main".into()),
            verb: Verb::PaneList,
        });
        assert_eq!(
            listed.program,
            translator_contract::Program("/test/herdr".into())
        );
        assert_eq!(
            listed.bounds,
            translator_contract::Bounds {
                timeout: translator_contract::Timeout(15),
                output_limit: translator_contract::OutputLimit(4096),
            }
        );
        let started = configuration.bind(emission_capsule_nexus::Herdr {
            session: signal_capsule_nexus::Session("main".into()),
            verb: Verb::AgentStart(AgentStart_Data {
                pane_id: signal_capsule_nexus::PaneId("pane".into()),
                command: signal_capsule_nexus::Command {
                    agent_name: signal_capsule_nexus::AgentName("probe".into()),
                    agent_kind: signal_capsule_nexus::AgentKind::Codex,
                    executable: signal_capsule_nexus::Executable::Configured,
                    string_vector: Vec::new(),
                },
                timeout: Timeout(27),
            }),
        });
        assert_eq!(
            started.bounds.timeout,
            translator_contract::Timeout(27),
            "the process deadline is the same value the Start will pass to Herdr"
        );
    }

    fn test_pane() -> signal_capsule_nexus::Pane {
        signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session("missing".into()),
            pane_id: signal_capsule_nexus::PaneId("pane".into()),
        }
    }

    #[test]
    fn a_refused_program_does_not_replace_the_configured_one() {
        use core_meta_capsule_nexus::Output;
        use meta_signal_capsule_nexus::{PathValue, Set, SettingName};
        let store = ConfigurationStore::default();
        let path = "/test/herdr";
        assert!(matches!(
            store.configure(Set::HerdrPath(PathValue(path.into())), || Ok(())),
            Output::Configured(_)
        ));
        let Output::ConfigureRefused(meta_signal_capsule_nexus::ConfigurationRefusal::Invalid(why)) =
            store.configure(Set::HerdrPath(PathValue("relative".into())), || Ok(()))
        else {
            panic!("a relative program was accepted");
        };
        assert_eq!(why.setting_name, SettingName::HerdrPath);
        assert_eq!(
            store.partial.read().unwrap().herdr.as_ref().unwrap().0,
            path
        );
    }

    #[test]
    fn the_nexus_keeps_a_valid_configured_budget_and_preserves_it_on_refusal() {
        use core_meta_capsule_nexus::Output;
        use meta_signal_capsule_nexus::{
            BudgetValue, DepthLimit, Keeper, NodeLimit, Set, SettingName,
        };
        let store = ConfigurationStore::default();
        let budget = BudgetValue {
            node_limit: NodeLimit(20),
            depth_limit: DepthLimit(4),
        };
        let applied = Set::TextBudget(budget.clone());
        let Output::Configured(answer) = store.configure(applied.clone(), || Ok(())) else {
            panic!("a valid text budget was refused");
        };
        assert_eq!(answer.set, applied);
        assert_eq!(answer.keeper, Keeper::Nexus);
        let invalid = Set::TextBudget(BudgetValue {
            node_limit: NodeLimit(1),
            depth_limit: DepthLimit(0),
        });
        let Output::ConfigureRefused(meta_signal_capsule_nexus::ConfigurationRefusal::Invalid(why)) =
            store.configure(invalid, || Ok(()))
        else {
            panic!("an invalid text budget was accepted");
        };
        assert_eq!(why.setting_name, SettingName::TextBudget);
        assert_eq!(
            store.partial.read().unwrap().text_budget.as_ref(),
            Some(&budget)
        );
    }

    #[test]
    fn peer_setting_captures_process_lifetime_and_remove_is_typed() {
        use core_meta_capsule_nexus::Output;
        use meta_signal_capsule_nexus::Set;
        use shared_translator::{PeerBinding, PeerId, PeerIdentity, ProcessId, UserId};

        let store = ConfigurationStore::default();
        let peer_id = PeerId("fixture".into());
        let binding = PeerBinding {
            peer_id: peer_id.clone(),
            peer_identity: PeerIdentity {
                user_id: UserId(i64::from(nix::unistd::getuid().as_raw())),
                process_id: ProcessId(i64::from(std::process::id())),
            },
        };
        assert!(matches!(
            store.configure(Set::Peer(binding), || Ok(())),
            Output::Configured(_)
        ));
        assert_eq!(
            store.peer_for(&shared_translator::Caller {
                user_id: UserId(i64::from(nix::unistd::getuid().as_raw())),
                process_id: ProcessId(i64::from(std::process::id())),
            }),
            Some((peer_id.clone(), 1))
        );
        assert!(matches!(
            store.configure(Set::RemovePeer(peer_id.clone()), || Ok(())),
            Output::Configured(_)
        ));
        assert_eq!(
            store.configure(Set::RemovePeer(peer_id.clone()), || Ok(())),
            Output::ConfigureRefused(
                meta_signal_capsule_nexus::ConfigurationRefusal::UnknownPeer(peer_id)
            )
        );
    }

    #[test]
    fn exited_pidfd_binding_is_not_admitted() {
        use meta_signal_capsule_nexus::Set;
        use shared_translator::{PeerBinding, PeerId, PeerIdentity, ProcessId, UserId};
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", "sleep 30"])
            .spawn()
            .expect("fixture child");
        let store = ConfigurationStore::default();
        let peer_id = PeerId("short-lived".into());
        let identity = PeerIdentity {
            user_id: UserId(i64::from(nix::unistd::getuid().as_raw())),
            process_id: ProcessId(i64::from(child.id())),
        };
        assert!(matches!(
            store.configure(
                Set::Peer(PeerBinding {
                    peer_id,
                    peer_identity: identity.clone(),
                }),
                || Ok(())
            ),
            core_meta_capsule_nexus::Output::Configured(_)
        ));
        child.kill().expect("terminate fixture child");
        child.wait().expect("reap fixture child");
        assert_eq!(
            store.peer_for(&shared_translator::Caller {
                user_id: identity.user_id,
                process_id: identity.process_id,
            }),
            None
        );
    }

    #[test]
    fn configured_peer_cannot_forge_the_serialized_caller() {
        use meta_signal_capsule_nexus::Set;
        use shared_translator::{PeerBinding, PeerId, PeerIdentity};
        let (client, _server) = std::os::unix::net::UnixStream::pair().expect("socket pair");
        let actual = capsule_nexus_wire::frame::peer_caller(&client).expect("caller");
        let peer_id = PeerId("peer".into());
        let dispatcher = Dispatcher::with_emitter(
            &test_paths(),
            Arc::new(CountingEmitter(std::sync::atomic::AtomicUsize::new(0))),
        );
        assert!(matches!(
            dispatcher.configuration.configure(
                Set::Peer(PeerBinding {
                    peer_id: peer_id.clone(),
                    peer_identity: PeerIdentity {
                        user_id: actual.user_id,
                        process_id: actual.process_id
                    },
                }),
                || Ok(())
            ),
            core_meta_capsule_nexus::Output::Configured(_)
        ));
        let authority = dispatcher.configuration.peer(&actual);
        let accepted = dispatcher.admitted(&authority, &actual, public_query("any", &actual));
        assert!(
            matches!(accepted, Some(((), ResolvedCall::Owned(shared_translator::Principal::Peer(bound), _))) if bound == peer_id),
            "matching kernel Caller admitted as its bound peer"
        );
        let forged = shared_translator::Caller {
            process_id: shared_translator::ProcessId(actual.process_id.0 + 1),
            ..actual
        };
        assert!(
            dispatcher
                .admitted(&authority, &actual, public_query("any", &forged))
                .is_none(),
            "forged Caller rejected"
        );
    }

    #[test]
    fn socket_emitter_waits_idle_then_bounds_progress_and_capacity() {
        use emission_capsule_nexus::{ExternalOutcome, Verb};
        use nexus_exchange::lane::{Kind, Lane, LaneReading, LaneWriting};
        use signal::{ByteViewable, Signalizable};
        use std::os::unix::net::UnixListener;

        let directory =
            std::env::temp_dir().join(format!("herdr-emitter-bounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).expect("fixture directory");
        let herdr = emission_capsule_nexus::Herdr {
            session: signal_capsule_nexus::Session("bounds".into()),
            verb: Verb::PaneList,
        };

        let timeout_socket = directory.join("timeout.sock");
        let timeout_listener = UnixListener::bind(&timeout_socket).expect("timeout listener");
        let timeout_peer = std::thread::spawn(move || {
            let (mut stream, _) = timeout_listener.accept().expect("timeout connection");
            let request = LaneReading::read_lane_frame(&mut stream, signal::MAXIMUM_SIGNAL_BYTES)
                .expect("emission request");
            assert_eq!(request.lane, Lane::EmissionSignal);
            assert_eq!(request.kind, Kind::Request);
            std::thread::sleep(Duration::from_millis(100));
            let answer = emission_capsule_nexus::Outcome::ExternalOutcome(
                ExternalOutcome::Started(signal_capsule_nexus::State::Idle),
            )
            .signalize()
            .expect("signalize answer");
            LaneWriting::write_lane_frame(
                &mut stream,
                &nexus_exchange::lane::Frame {
                    lane: Lane::EmissionSignal,
                    kind: Kind::Answered,
                    payload: answer.bytes().to_vec(),
                },
                signal::MAXIMUM_SIGNAL_BYTES,
            )
            .expect("emission answer");
        });
        let emitter = SocketEmitter {
            lane: EmissionLane::from(timeout_socket),
        };
        let mut configuration = (*test_configuration()).clone();
        configuration.transport_timeout = Duration::from_millis(10);
        let began = Instant::now();
        assert!(matches!(
            emitter.emit(&configuration, herdr.clone()),
            Ok(ExternalOutcome::Started(signal_capsule_nexus::State::Idle))
        ));
        assert!(began.elapsed() >= Duration::from_millis(90));
        timeout_peer.join().expect("timeout peer");

        let capacity_socket = directory.join("capacity.sock");
        let capacity_listener = UnixListener::bind(&capacity_socket).expect("capacity listener");
        let capacity_peer = std::thread::spawn(move || {
            let _ = capacity_listener.accept().expect("capacity connection");
        });
        let emitter = SocketEmitter {
            lane: EmissionLane::from(capacity_socket),
        };
        configuration.frame_capacity_bytes = 1;
        assert!(emitter.emit(&configuration, herdr).is_err());
        capacity_peer.join().expect("capacity peer");
        std::fs::remove_dir_all(directory).expect("fixture cleanup");
    }

    /// A failed emission lane reaches the caller as the lane's failure,
    /// apart from every outcome the world answers: the translator not
    /// reached or declining is unavailable, an answer not read is uncertain,
    /// and a close whose lane failed never reads as a pane already gone.
    #[test]
    fn a_failed_emission_lane_is_never_an_outcome_the_world_answered() {
        use emission_capsule_nexus::Verb;
        use nexus_exchange::lane::{Kind, Lane, LaneReading, LaneWriting};
        use signal::{ByteViewable, Signalizable};
        use std::os::unix::net::UnixListener;

        let directory =
            std::env::temp_dir().join(format!("herdr-emitter-lane-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).expect("fixture directory");
        let herdr = emission_capsule_nexus::Herdr {
            session: signal_capsule_nexus::Session("lane".into()),
            verb: Verb::PaneClose(signal_capsule_nexus::PaneId("pane".into())),
        };
        let configuration = test_configuration();
        let translator = |name: &str, answer: Option<nexus_exchange::lane::Frame>| {
            let socket = directory.join(name);
            let listener = UnixListener::bind(&socket).expect("translator listener");
            let answering = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().expect("Nexus connection");
                LaneReading::read_lane_frame(&mut stream, signal::MAXIMUM_SIGNAL_BYTES)
                    .expect("emission request");
                if let Some(answer) = answer {
                    LaneWriting::write_lane_frame(
                        &mut stream,
                        &answer,
                        signal::MAXIMUM_SIGNAL_BYTES,
                    )
                    .expect("emission answer");
                }
            });
            (
                SocketEmitter {
                    lane: EmissionLane::from(socket),
                },
                answering,
            )
        };

        let unreached = SocketEmitter {
            lane: EmissionLane::from(directory.join("absent.sock")),
        };
        let outcome = unreached.emit(&configuration, herdr.clone());
        assert!(matches!(outcome, Err(Unobserved::Unsubmitted)));
        assert!(matches!(
            outcome.closed(),
            capsule_nexus_core::ExternalResult::Unobserved(_)
        ));

        let (declining, answering) = translator(
            "declining.sock",
            Some(nexus_exchange::lane::Frame {
                lane: Lane::EmissionSignal,
                kind: Kind::Failed,
                payload: nexus_serving::Rejection::Unadmitted
                    .signalize()
                    .expect("rejection signal")
                    .bytes()
                    .to_vec(),
            }),
        );
        let outcome = declining.emit(&configuration, herdr.clone());
        answering.join().expect("declining translator");
        assert!(matches!(
            outcome,
            Err(nexus_serving::Unobserved::Rejected(
                nexus_serving::Rejection::Unadmitted
            ))
        ));
        assert!(matches!(
            outcome.closed(),
            capsule_nexus_core::ExternalResult::Unobserved(_)
        ));

        let (silent, answering) = translator("silent.sock", None);
        let outcome = silent.emit(&configuration, herdr);
        answering.join().expect("silent translator");
        assert_eq!(outcome, Err(Unobserved::Unanswered));
        assert_eq!(
            outcome.closed(),
            capsule_nexus_core::ExternalResult::Unobserved(Unobserved::Unanswered)
        );
        std::fs::remove_dir_all(directory).expect("fixture cleanup");
    }

    #[test]
    fn four_unowned_mutations_stop_before_the_emitter() {
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Input, Keys, Label, Press_Data, Program,
            Prompt_Data, Start_Data, Text,
        };
        let emitter = Arc::new(CountingEmitter(std::sync::atomic::AtomicUsize::new(0)));
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let pane = test_pane();
        let configuration = test_configuration();
        let command = Command {
            agent_name: AgentName("probe".into()),
            agent_kind: AgentKind::Codex,
            executable: Executable::Explicit(Program("/bin/true".into())),
            string_vector: Vec::new(),
        };
        let queries = [
            Input::Start(Start_Data {
                pane: pane.clone(),
                command,
                label: Label("label".into()),
            }),
            Input::Prompt(Prompt_Data {
                pane: pane.clone(),
                text: Text("hello".into()),
            }),
            Input::Press(Press_Data {
                pane: pane.clone(),
                keys: Keys(vec!["x".into()]),
            }),
            Input::Close(pane),
        ];
        for query in queries {
            let response = dispatcher.dispatch(query, Arc::clone(&configuration));
            let outcome = match response {
                signal_capsule_nexus::Output::Started(outcome)
                | signal_capsule_nexus::Output::Prompted(outcome)
                | signal_capsule_nexus::Output::Pressed(outcome)
                | signal_capsule_nexus::Output::Closed(outcome) => outcome,
                _ => panic!("mutation response"),
            };
            assert!(matches!(outcome, signal_capsule_nexus::Outcome::Unknown(_)));
        }
        assert_eq!(emitter.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[test]
    fn empty_owned_list_is_complete_without_external_observation() {
        let emitter = Arc::new(CountingEmitter(std::sync::atomic::AtomicUsize::new(0)));
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let response = dispatcher.dispatch(
            signal_capsule_nexus::Input::List(signal_capsule_nexus::Session("empty".into())),
            test_configuration(),
        );
        assert!(matches!(
            response,
            signal_capsule_nexus::Output::Listed(signal_capsule_nexus::Outcome::Listed(ref panes)) if panes.is_empty()
        ));
        assert_eq!(emitter.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    struct StaleListEmitter {
        pane: signal_capsule_nexus::Pane,
        list_started: std::sync::mpsc::Sender<()>,
        release_list: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    }

    fn pane_listing(pane: &signal_capsule_nexus::Pane) -> emission_capsule_nexus::PaneListing {
        emission_capsule_nexus::PaneListing {
            pane: pane.clone(),
            terminal_id: emission_capsule_nexus::TerminalId("terminal".into()),
            workspace_id: emission_capsule_nexus::WorkspaceId("workspace".into()),
            tab_id: emission_capsule_nexus::TabId("tab".into()),
        }
    }

    fn agent_listing(
        pane: &signal_capsule_nexus::Pane,
        state: signal_capsule_nexus::State,
    ) -> emission_capsule_nexus::AgentListing {
        emission_capsule_nexus::AgentListing {
            pane: pane.clone(),
            terminal_id: emission_capsule_nexus::TerminalId("terminal".into()),
            workspace_id: emission_capsule_nexus::WorkspaceId("workspace".into()),
            tab_id: emission_capsule_nexus::TabId("tab".into()),
            state,
        }
    }

    impl ExternalEmitter for StaleListEmitter {
        fn emit(
            &self,
            _configuration: &ReadyCoreConfiguration,
            herdr: emission_capsule_nexus::Herdr,
        ) -> EmissionResult {
            use emission_capsule_nexus::{ExternalOutcome, Verb};
            Ok(match herdr.verb {
                Verb::WorkspaceCreate(_) => ExternalOutcome::Created(self.pane.clone()),
                Verb::AgentStart(_) => ExternalOutcome::Started(signal_capsule_nexus::State::Busy),
                Verb::PaneList => {
                    self.list_started.send(()).expect("announce list");
                    self.release_list
                        .lock()
                        .expect("release lock")
                        .recv()
                        .expect("release list");
                    ExternalOutcome::Panes(vec![pane_listing(&self.pane)])
                }
                Verb::AgentList => ExternalOutcome::Agents(vec![agent_listing(
                    &self.pane,
                    signal_capsule_nexus::State::Open,
                )]),
                _ => ExternalOutcome::Done,
            })
        }
    }

    #[test]
    fn stale_list_finishing_after_start_preserves_started_state() {
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Input, Label, Name, Program, Root,
            Start_Data, Value, Variable, Workspace,
        };
        let pane = signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session("race".into()),
            pane_id: signal_capsule_nexus::PaneId("pane".into()),
        };
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let emitter = Arc::new(StaleListEmitter {
            pane: pane.clone(),
            list_started: started_tx,
            release_list: std::sync::Mutex::new(release_rx),
        });
        let dispatcher = Arc::new(Dispatcher::with_emitter(&test_paths(), emitter));
        let configuration = test_configuration();
        let created = dispatcher.dispatch(
            Input::Create(Workspace {
                session: pane.session.clone(),
                root: Root("/tmp".into()),
                variable_vector: vec![Variable {
                    name: Name("A".into()),
                    value: Value("B".into()),
                }],
            }),
            Arc::clone(&configuration),
        );
        assert!(matches!(
            created,
            signal_capsule_nexus::Output::Created(signal_capsule_nexus::Outcome::Created(_))
        ));

        let listing_dispatcher = Arc::clone(&dispatcher);
        let listing_configuration = Arc::clone(&configuration);
        let session = pane.session.clone();
        let listing = std::thread::spawn(move || {
            listing_dispatcher.dispatch(Input::List(session), listing_configuration)
        });
        started_rx
            .recv()
            .expect("list entered external observation");
        let started = dispatcher.dispatch(
            Input::Start(Start_Data {
                pane: pane.clone(),
                command: Command {
                    agent_name: AgentName("probe".into()),
                    agent_kind: AgentKind::Codex,
                    executable: Executable::Explicit(Program("/bin/true".into())),
                    string_vector: Vec::new(),
                },
                label: Label("flow".into()),
            }),
            configuration,
        );
        assert!(matches!(
            started,
            signal_capsule_nexus::Output::Started(signal_capsule_nexus::Outcome::Done)
        ));
        release_tx.send(()).expect("release stale list");
        let listed = listing.join().expect("listing thread");
        let signal_capsule_nexus::Output::Listed(signal_capsule_nexus::Outcome::Listed(known)) =
            listed
        else {
            panic!("complete list");
        };
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].state, signal_capsule_nexus::State::Busy);
    }

    struct LostCreationEmitter {
        pane: signal_capsule_nexus::Pane,
        creation_id: std::sync::Mutex<Option<signal_capsule_nexus::CreationId>>,
        creates: std::sync::atomic::AtomicUsize,
        matching_marker: bool,
        workspace_failures: std::sync::Mutex<Vec<nexus_serving::Unobserved>>,
    }

    impl ExternalEmitter for LostCreationEmitter {
        fn emit(
            &self,
            _configuration: &ReadyCoreConfiguration,
            herdr: emission_capsule_nexus::Herdr,
        ) -> EmissionResult {
            use emission_capsule_nexus::{ExternalOutcome, Verb, WorkspaceId, WorkspaceListing};
            Ok(match herdr.verb {
                Verb::WorkspaceCreate(data) => {
                    self.creates
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    *self.creation_id.lock().expect("creation id") = Some(data.creation_id);
                    ExternalOutcome::Uncertain
                }
                Verb::WorkspaceList => {
                    if let Some(reason) = self
                        .workspace_failures
                        .lock()
                        .expect("workspace failures")
                        .pop()
                    {
                        return Err(reason);
                    }
                    let creation_id = self.creation_id.lock().expect("creation id").clone();
                    ExternalOutcome::Workspaces(
                        creation_id
                            .into_iter()
                            .map(|creation_id| WorkspaceListing {
                                workspace_id: WorkspaceId("workspace".into()),
                                workspace_label: if self.matching_marker {
                                    emission_capsule_nexus::managed_workspace_label(&creation_id)
                                } else {
                                    emission_capsule_nexus::WorkspaceLabel("unrelated".into())
                                },
                            })
                            .collect(),
                    )
                }
                Verb::PaneList => ExternalOutcome::Panes(vec![pane_listing(&self.pane)]),
                Verb::AgentList => ExternalOutcome::Agents(Vec::new()),
                _ => ExternalOutcome::Done,
            })
        }
    }

    #[test]
    fn failed_workspace_lookup_preserves_listing_and_later_adopts_without_recreating() {
        use signal_capsule_nexus::{
            Input, Name, Outcome, Output, Root, Value, Variable, Workspace,
        };
        let pane = signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session("reconcile".into()),
            pane_id: signal_capsule_nexus::PaneId("pane".into()),
        };
        let emitter = Arc::new(LostCreationEmitter {
            pane: pane.clone(),
            creation_id: std::sync::Mutex::new(None),
            creates: std::sync::atomic::AtomicUsize::new(0),
            matching_marker: true,
            workspace_failures: std::sync::Mutex::new(vec![nexus_serving::Unobserved::Unanswered]),
        });
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let configuration = test_configuration();
        let created = dispatcher.dispatch(
            Input::Create(Workspace {
                session: pane.session.clone(),
                root: Root("/tmp/reconcile".into()),
                variable_vector: vec![Variable {
                    name: Name("A".into()),
                    value: Value("B".into()),
                }],
            }),
            Arc::clone(&configuration),
        );
        assert!(matches!(created, Output::Created(Outcome::Uncertain)));

        let listed = dispatcher.dispatch(
            Input::List(pane.session.clone()),
            Arc::clone(&configuration),
        );
        assert_eq!(
            listed,
            Output::Listed(Outcome::Listed(Vec::new())),
            "the pane and agent observation succeeded; only adoption must wait"
        );

        for _ in 0..2 {
            let listed = dispatcher.dispatch(
                Input::List(pane.session.clone()),
                Arc::clone(&configuration),
            );
            assert!(matches!(
                listed,
                Output::Listed(Outcome::Listed(ref known))
                    if known.len() == 1 && known[0].pane == pane
            ));
        }
        assert_eq!(emitter.creates.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn unrelated_workspace_marker_is_not_adopted() {
        use signal_capsule_nexus::{Input, Outcome, Output, Root, Workspace};
        let pane = signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session("unrelated".into()),
            pane_id: signal_capsule_nexus::PaneId("pane".into()),
        };
        let emitter = Arc::new(LostCreationEmitter {
            pane: pane.clone(),
            creation_id: std::sync::Mutex::new(None),
            creates: std::sync::atomic::AtomicUsize::new(0),
            matching_marker: false,
            workspace_failures: Default::default(),
        });
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let configuration = test_configuration();
        assert!(matches!(
            dispatcher.dispatch(
                Input::Create(Workspace {
                    session: pane.session.clone(),
                    root: Root("/tmp/unrelated".into()),
                    variable_vector: Vec::new(),
                }),
                Arc::clone(&configuration),
            ),
            Output::Created(Outcome::Uncertain)
        ));
        assert!(matches!(
            dispatcher.dispatch(Input::List(pane.session), configuration),
            Output::Listed(Outcome::Listed(ref known)) if known.is_empty()
        ));
        assert_eq!(emitter.creates.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    struct SubscriptionEmitter {
        pane: signal_capsule_nexus::Pane,
        listings:
            std::sync::Mutex<std::collections::VecDeque<emission_capsule_nexus::ExternalOutcome>>,
        list_count: std::sync::atomic::AtomicUsize,
        list_start_timeouts: std::sync::Mutex<Vec<Duration>>,
        close_outcome: std::sync::Mutex<Option<emission_capsule_nexus::ExternalOutcome>>,
    }

    impl ExternalEmitter for SubscriptionEmitter {
        fn emit(
            &self,
            configuration: &ReadyCoreConfiguration,
            herdr: emission_capsule_nexus::Herdr,
        ) -> EmissionResult {
            use emission_capsule_nexus::{ExternalOutcome, Verb};
            Ok(match herdr.verb {
                Verb::WorkspaceCreate(_) => ExternalOutcome::Created(self.pane.clone()),
                Verb::AgentStart(_) => ExternalOutcome::Started(signal_capsule_nexus::State::Busy),
                Verb::PaneList => {
                    self.list_start_timeouts
                        .lock()
                        .expect("list configurations")
                        .push(configuration.start_timeout);
                    self.list_count
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    ExternalOutcome::Panes(vec![pane_listing(&self.pane)])
                }
                Verb::AgentList => self
                    .listings
                    .lock()
                    .expect("listings")
                    .pop_front()
                    .unwrap_or_else(|| {
                        ExternalOutcome::Agents(vec![agent_listing(
                            &self.pane,
                            signal_capsule_nexus::State::Open,
                        )])
                    }),
                Verb::PaneClose(_) => self
                    .close_outcome
                    .lock()
                    .expect("close outcome")
                    .take()
                    .unwrap_or(ExternalOutcome::Done),
                _ => ExternalOutcome::Done,
            })
        }
    }

    fn started_dispatcher(
        listings: Vec<emission_capsule_nexus::ExternalOutcome>,
    ) -> (
        Dispatcher,
        Arc<SubscriptionEmitter>,
        signal_capsule_nexus::Pane,
    ) {
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Input, Label, Program, Root, Start_Data,
            Workspace,
        };
        let pane = signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session("subscription".into()),
            pane_id: signal_capsule_nexus::PaneId("pane".into()),
        };
        let emitter = Arc::new(SubscriptionEmitter {
            pane: pane.clone(),
            listings: std::sync::Mutex::new(listings.into()),
            list_count: std::sync::atomic::AtomicUsize::new(0),
            list_start_timeouts: std::sync::Mutex::new(Vec::new()),
            close_outcome: std::sync::Mutex::new(None),
        });
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let configuration = test_configuration();
        let created = dispatcher.dispatch(
            Input::Create(Workspace {
                session: pane.session.clone(),
                root: Root("/tmp".into()),
                variable_vector: Vec::new(),
            }),
            Arc::clone(&configuration),
        );
        assert!(matches!(
            created,
            signal_capsule_nexus::Output::Created(signal_capsule_nexus::Outcome::Created(_))
        ));
        let started = dispatcher.dispatch(
            Input::Start(Start_Data {
                pane: pane.clone(),
                command: Command {
                    agent_name: AgentName("probe".into()),
                    agent_kind: AgentKind::Codex,
                    executable: Executable::Explicit(Program("/bin/true".into())),
                    string_vector: Vec::new(),
                },
                label: Label("flow".into()),
            }),
            configuration,
        );
        assert!(matches!(
            started,
            signal_capsule_nexus::Output::Started(signal_capsule_nexus::Outcome::Done)
        ));
        (dispatcher, emitter, pane)
    }

    fn read_subscription(
        stream: &mut std::os::unix::net::UnixStream,
    ) -> capsule_nexus_wire::public_call::Output {
        use signal::{FrameReading, Restorable, Signal};
        let body = stream
            .read_frame(signal::FrameCapacity::from(4096))
            .expect("subscription frame");
        match Signal::<signal::Delivery<capsule_nexus_wire::public_call::Output>>::from(Vec::from(
            body,
        ))
        .restore()
        .expect("typed delivery")
        {
            signal::Delivery::Answer(answer) => answer,
            other => panic!("a subscription answers on its exchange, got {other:?}"),
        }
    }

    #[test]
    fn ownership_is_partitioned_by_principal() {
        use signal_capsule_nexus::{Input, Outcome, Output};
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        let other = shared_translator::Principal::Peer(shared_translator::PeerId("other".into()));
        assert_eq!(
            dispatcher
                .dispatch_as(
                    other.clone(),
                    Input::List(pane.session.clone()),
                    test_configuration(),
                )
                .answered()
                .expect("List is answered"),
            Output::Listed(Outcome::Listed(Vec::new()))
        );
        let before = emitter.list_count.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            dispatcher
                .dispatch_as(other, Input::Close(pane.clone()), test_configuration())
                .answered()
                .expect("Close is answered"),
            Output::Closed(Outcome::Unknown(pane))
        );
        assert_eq!(
            emitter.list_count.load(std::sync::atomic::Ordering::SeqCst),
            before,
            "foreign ownership must stop before external observation"
        );
    }

    #[test]
    fn subscription_opens_on_the_live_panes_then_tells_one_harness_loss() {
        use emission_capsule_nexus::ExternalOutcome;
        use signal_capsule_nexus::State;
        let (dispatcher, _emitter, pane) = started_dispatcher(vec![
            ExternalOutcome::Uncertain,
            ExternalOutcome::Agents(vec![agent_listing(
                &pane_for("subscription", "pane"),
                State::Open,
            )]),
        ]);
        let mut client = dispatcher.subscribe(pane.session.clone(), test_configuration());
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(
            read_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert_eq!(read_frame(&mut client), changed(&pane, State::Dead));
        assert_quiet(&mut client, 35, "repeated loss must not tell Dead twice");
    }

    fn pane_for(session: &str, pane: &str) -> signal_capsule_nexus::Pane {
        signal_capsule_nexus::Pane {
            session: signal_capsule_nexus::Session(session.into()),
            pane_id: signal_capsule_nexus::PaneId(pane.into()),
        }
    }

    type Frame = signal::Frame<signal_capsule_nexus::Panes, signal_capsule_nexus::Known>;

    fn known(
        pane: &signal_capsule_nexus::Pane,
        label: Option<&str>,
        state: signal_capsule_nexus::State,
    ) -> signal_capsule_nexus::Known {
        signal_capsule_nexus::Known {
            pane: pane.clone(),
            label_option: label.map(|label| signal_capsule_nexus::Label(label.into())),
            state,
            attempt: signal_capsule_nexus::Attempt::Settled,
        }
    }

    fn opened(panes: Vec<signal_capsule_nexus::Known>) -> Frame {
        signal::Frame::Opened(signal_capsule_nexus::Panes(panes))
    }

    fn changed(pane: &signal_capsule_nexus::Pane, state: signal_capsule_nexus::State) -> Frame {
        signal::Frame::Changed(known(pane, Some("flow"), state))
    }

    /// The next frame of the subscription on the first exchange.
    fn read_frame(stream: &mut std::os::unix::net::UnixStream) -> Frame {
        match read_subscription(stream) {
            capsule_nexus_wire::public_call::Output::Answered(output) => match output.0 {
                signal_capsule_nexus::Output::Subscribed(frame) => frame,
                other => panic!("a subscription answers with its frames, got {other:?}"),
            },
            other => panic!("a subscription is answered, got {other:?}"),
        }
    }

    fn assert_quiet(stream: &mut std::os::unix::net::UnixStream, milliseconds: u64, why: &str) {
        use signal::FrameReading;
        stream
            .set_read_timeout(Some(Duration::from_millis(milliseconds)))
            .expect("short timeout");
        assert!(
            stream
                .read_frame(signal::FrameCapacity::from(4096))
                .is_err(),
            "{why}"
        );
    }

    #[test]
    fn two_subscribers_share_one_session_poll_source() {
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        let baseline = emitter.list_count.load(std::sync::atomic::Ordering::SeqCst);
        let started = std::time::Instant::now();
        let mut first = dispatcher.subscribe(pane.session.clone(), test_configuration());
        let mut second = dispatcher.subscribe(pane.session.clone(), test_configuration());
        first
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        second
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        let _ = read_frame(&mut first);
        let _ = read_frame(&mut second);
        assert_eq!(dispatcher.subscription_source_count(), 1);
        // Readiness: wait until the shared source has polled enough times to
        // show its cadence, within a deadline.
        let wanted = baseline + 6;
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut polls = emitter.list_count.load(std::sync::atomic::Ordering::SeqCst);
        while polls < wanted && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
            polls = emitter.list_count.load(std::sync::atomic::Ordering::SeqCst);
        }
        let elapsed = started.elapsed();
        assert!(polls >= wanted, "shared source did not poll, got {polls}");
        // One source polls once per interval; two independent sources would
        // poll about twice as often. The bound scales with the time actually
        // elapsed, so load only loosens it.
        let interval = test_configuration().polling;
        let allowed = (elapsed.as_millis() / interval.as_millis()) as usize + 2;
        assert!(
            polls - baseline <= allowed,
            "one shared source should poll at one cadence, got {} in {elapsed:?}",
            polls - baseline
        );
    }

    #[test]
    fn quiet_disconnected_subscriber_releases_its_shared_poll_source() {
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        let mut client = dispatcher.subscribe(pane.session.clone(), test_configuration());
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        let _ = read_frame(&mut client);
        assert_eq!(dispatcher.subscription_source_count(), 1);
        drop(client);
        let deadline = std::time::Instant::now() + Duration::from_millis(250);
        while dispatcher.subscription_source_count() != 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            dispatcher.subscription_source_count(),
            0,
            "the last stream takes the Publisher"
        );
        // The feed ends with the Publisher: no observation follows it.
        std::thread::sleep(test_configuration().polling * 3);
        let after = emitter.list_count.load(std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(test_configuration().polling * 5);
        assert_eq!(
            emitter.list_count.load(std::sync::atomic::Ordering::SeqCst),
            after,
            "no feed observes a session without a subscriber"
        );
    }

    #[test]
    fn each_change_arrives_once_and_in_order() {
        use emission_capsule_nexus::ExternalOutcome;
        use signal_capsule_nexus::State;
        let pane = pane_for("subscription", "pane");
        let (dispatcher, _emitter, _) = started_dispatcher(vec![
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Idle)]),
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Idle)]),
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Busy)]),
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Busy)]),
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Idle)]),
        ]);
        let mut client = dispatcher.subscribe(pane.session.clone(), test_configuration());
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(
            read_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        for state in [State::Idle, State::Busy, State::Idle, State::Dead] {
            assert_eq!(read_frame(&mut client), changed(&pane, state));
        }
        assert_quiet(&mut client, 35, "an unchanged observation tells nothing");
    }

    #[test]
    fn a_non_owner_may_subscribe_and_observes_every_pane_of_the_session() {
        use signal_capsule_nexus::{Input, Outcome, Output, State};
        let (dispatcher, _emitter, pane) = started_dispatcher(Vec::new());
        let stranger = shared_translator::UserId(i64::from(nix::unistd::getuid().as_raw()) + 4242);
        let mut client = dispatcher.subscribe_as(
            PublicAuthority::Translator,
            stranger,
            pane.session.clone(),
            test_configuration(),
        );
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(
            read_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert_eq!(
            dispatcher
                .dispatch_as(
                    shared_translator::Principal::Login(stranger),
                    Input::Close(pane.clone()),
                    test_configuration(),
                )
                .answered()
                .expect("Close is answered"),
            Output::Closed(Outcome::Unknown(pane)),
            "acting stays the owner's"
        );
    }

    #[test]
    fn late_subscriber_cursor_does_not_repeat_its_current_state() {
        use emission_capsule_nexus::ExternalOutcome;
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Input, Label, Program, Start_Data, State,
        };
        let pane = pane_for("subscription", "pane");
        let (dispatcher, _emitter, _) = started_dispatcher(vec![
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Idle)]),
            ExternalOutcome::Agents(vec![agent_listing(&pane, State::Busy)]),
        ]);
        let slow = Arc::new(ReadyCoreConfiguration {
            polling: Duration::from_millis(100),
            ..(*test_configuration()).clone()
        });
        *dispatcher
            .configuration
            .current
            .write()
            .expect("configuration") = Some(Arc::clone(&slow));
        let mut client_a = dispatcher.subscribe(pane.session.clone(), Arc::clone(&slow));
        client_a
            .set_read_timeout(Some(Duration::from_millis(300)))
            .expect("timeout a");
        assert_eq!(
            read_frame(&mut client_a),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert_eq!(read_frame(&mut client_a), changed(&pane, State::Idle));

        let started = dispatcher.dispatch(
            Input::Start(Start_Data {
                pane: pane.clone(),
                command: Command {
                    agent_name: AgentName("probe".into()),
                    agent_kind: AgentKind::Codex,
                    executable: Executable::Explicit(Program("/bin/true".into())),
                    string_vector: Vec::new(),
                },
                label: Label("flow".into()),
            }),
            Arc::clone(&slow),
        );
        assert!(matches!(
            started,
            signal_capsule_nexus::Output::Started(signal_capsule_nexus::Outcome::Done)
        ));
        let mut client_b = dispatcher.subscribe(pane.session.clone(), Arc::clone(&slow));
        client_b
            .set_read_timeout(Some(Duration::from_millis(300)))
            .expect("timeout b");
        assert_eq!(
            read_frame(&mut client_b),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert_eq!(read_frame(&mut client_a), changed(&pane, State::Busy));
        assert_quiet(
            &mut client_b,
            35,
            "late subscriber must not receive its current Busy twice",
        );
    }

    #[test]
    fn a_subscribe_configured_before_a_resize_opens_at_the_new_capacity() {
        use futures_util::StreamExt;
        use signal_capsule_nexus::State;
        let (dispatcher, _emitter, pane) = started_dispatcher(Vec::new());
        // The fixture configured capacity 8; a Subscribe whose caller read
        // its configuration then still opens at what the actor holds now.
        assert!(matches!(
            dispatcher.configuration.configure(
                meta_signal_capsule_nexus::Set::SubscriberCapacity(1),
                || Ok(())
            ),
            core_meta_capsule_nexus::Output::Configured(_)
        ));
        let session = pane.session.clone();
        let subscription = settled(
            dispatcher
                .capsule
                .ask(Subscribe {
                    session: session.clone(),
                })
                .blocking_send(),
        )
        .expect("subscribes");
        let mut stream = subscription.stream;
        for state in [State::Idle, State::Busy] {
            let (captured, pending, _) = settled(
                dispatcher
                    .capsule
                    .ask(CaptureListing {
                        session: session.clone(),
                    })
                    .blocking_send(),
            )
            .expect("captures");
            dispatcher
                .capsule
                .ask(FinishObservation {
                    session: session.clone(),
                    captured,
                    pending,
                    adoption: None,
                    external: capsule_nexus_core::ExternalResult::Succeeded(vec![
                        emission_capsule_nexus::PaneObservation {
                            pane: pane.clone(),
                            state,
                        },
                    ]),
                })
                .blocking_send()
                .expect("observes");
        }
        let (opened, second) =
            test_runtime().block_on(async { (stream.next().await, stream.next().await) });
        assert!(matches!(opened, Some(signal::Frame::Opened(_))));
        assert!(
            matches!(second, Some(signal::Frame::Lagged(_))),
            "two changes past a capacity of one lag the stream, got {second:?} instead of the old capacity's Changed"
        );
    }

    #[test]
    fn active_subscription_reads_replaced_configuration() {
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        let _client = dispatcher.subscribe(pane.session, test_configuration());
        while emitter.list_count.load(std::sync::atomic::Ordering::SeqCst) < 1 {
            std::thread::sleep(Duration::from_millis(2));
        }
        let replacement = Arc::new(ReadyCoreConfiguration {
            start_timeout: Duration::from_millis(25),
            transport_timeout: Duration::from_millis(40),
            ..(*test_configuration()).clone()
        });
        *dispatcher
            .configuration
            .current
            .write()
            .expect("configuration") = Some(replacement);
        let deadline = Instant::now() + Duration::from_millis(300);
        while !emitter
            .list_start_timeouts
            .lock()
            .expect("configurations")
            .iter()
            .any(|timeout| *timeout == Duration::from_millis(25))
        {
            assert!(
                Instant::now() < deadline,
                "subscription did not adopt replaced configuration"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn successful_close_tells_one_dead_and_a_later_opened_holds_no_dead_pane() {
        use signal_capsule_nexus::{Input, Outcome, Output, State};
        let (dispatcher, _emitter, pane) = started_dispatcher(Vec::new());
        let configuration = test_configuration();
        let mut client = dispatcher.subscribe(pane.session.clone(), Arc::clone(&configuration));
        client
            .set_read_timeout(Some(Duration::from_millis(150)))
            .expect("timeout");
        assert_eq!(
            read_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert!(matches!(
            dispatcher.dispatch(Input::Close(pane.clone()), Arc::clone(&configuration)),
            Output::Closed(Outcome::Done)
        ));
        assert_eq!(read_frame(&mut client), changed(&pane, State::Dead));
        assert_quiet(&mut client, 40, "Dead is told once");

        let mut late = dispatcher.subscribe(pane.session, configuration);
        late.set_read_timeout(Some(Duration::from_millis(150)))
            .expect("late timeout");
        assert_eq!(read_frame(&mut late), opened(Vec::new()));
        assert_quiet(
            &mut late,
            40,
            "a late subscriber is told nothing of a closed pane",
        );
    }

    #[test]
    fn externally_absent_owned_pane_is_released_and_publishes_one_dead() {
        use emission_capsule_nexus::ExternalOutcome;
        use signal_capsule_nexus::{ErrorCode, Input, Message, Outcome, Output, Refusal, State};
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        *emitter.close_outcome.lock().expect("close outcome") =
            Some(ExternalOutcome::Refused(Refusal {
                error_code: ErrorCode("pane_not_found".into()),
                message: Message("pane is already absent".into()),
                exit_status_option: None,
            }));
        let configuration = test_configuration();
        let mut client = dispatcher.subscribe(pane.session.clone(), Arc::clone(&configuration));
        client
            .set_read_timeout(Some(Duration::from_millis(150)))
            .expect("timeout");
        let _ = read_frame(&mut client);

        assert!(matches!(
            dispatcher.dispatch(Input::Close(pane.clone()), Arc::clone(&configuration)),
            Output::Closed(Outcome::Done)
        ));
        assert_eq!(read_frame(&mut client), changed(&pane, State::Dead));
        assert!(matches!(
            dispatcher.dispatch(Input::List(pane.session), configuration),
            Output::Listed(Outcome::Listed(ref known)) if known.is_empty()
        ));
    }

    #[test]
    fn another_close_refusal_retains_ownership() {
        use emission_capsule_nexus::ExternalOutcome;
        use signal_capsule_nexus::{ErrorCode, Input, Message, Outcome, Output, Refusal};
        let (dispatcher, emitter, pane) = started_dispatcher(Vec::new());
        *emitter.close_outcome.lock().expect("close outcome") =
            Some(ExternalOutcome::Refused(Refusal {
                error_code: ErrorCode("workspace_busy".into()),
                message: Message("still present".into()),
                exit_status_option: None,
            }));
        let configuration = test_configuration();
        let mut client = dispatcher.subscribe(pane.session.clone(), Arc::clone(&configuration));
        client
            .set_read_timeout(Some(Duration::from_millis(80)))
            .expect("timeout");
        let _ = read_frame(&mut client);

        assert!(matches!(
            dispatcher.dispatch(Input::Close(pane.clone()), Arc::clone(&configuration)),
            Output::Closed(Outcome::Refused(ref refusal)) if refusal.error_code.0 == "workspace_busy"
        ));
        assert!(matches!(
            dispatcher.dispatch(Input::List(pane.session), configuration),
            Output::Listed(Outcome::Listed(ref known)) if known.len() == 1
        ));
    }

    #[test]
    fn stale_poll_finishing_after_close_cannot_reopen_the_pane() {
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Input, Label, Outcome, Output, Program,
            Root, Start_Data, State, Workspace,
        };
        let pane = pane_for("stale-close", "pane");
        let (poll_started_tx, poll_started_rx) = std::sync::mpsc::channel();
        let (release_poll_tx, release_poll_rx) = std::sync::mpsc::channel();
        let emitter = Arc::new(StaleListEmitter {
            pane: pane.clone(),
            list_started: poll_started_tx,
            release_list: std::sync::Mutex::new(release_poll_rx),
        });
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter);
        let configuration = test_configuration();
        assert!(matches!(
            dispatcher.dispatch(
                Input::Create(Workspace {
                    session: pane.session.clone(),
                    root: Root("/tmp".into()),
                    variable_vector: Vec::new(),
                }),
                Arc::clone(&configuration),
            ),
            Output::Created(Outcome::Created(_))
        ));
        assert!(matches!(
            dispatcher.dispatch(
                Input::Start(Start_Data {
                    pane: pane.clone(),
                    command: Command {
                        agent_name: AgentName("probe".into()),
                        agent_kind: AgentKind::Codex,
                        executable: Executable::Explicit(Program("/bin/true".into())),
                        string_vector: Vec::new(),
                    },
                    label: Label("flow".into()),
                }),
                Arc::clone(&configuration),
            ),
            Output::Started(Outcome::Done)
        ));

        let mut client = dispatcher.subscribe(pane.session.clone(), Arc::clone(&configuration));
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(
            read_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        poll_started_rx
            .recv()
            .expect("old poll reached external List");

        assert!(matches!(
            dispatcher.dispatch(Input::Close(pane.clone()), Arc::clone(&configuration)),
            Output::Closed(Outcome::Done)
        ));
        assert_eq!(read_frame(&mut client), changed(&pane, State::Dead));
        release_poll_tx.send(()).expect("release stale poll");
        assert_quiet(
            &mut client,
            80,
            "the stale pre-Close List must not publish Open after terminal Dead",
        );
    }

    #[test]
    fn session_observation_survives_rebinding_and_removing_a_peer() {
        use meta_signal_capsule_nexus::Set;
        use shared_translator::{PeerBinding, PeerId, PeerIdentity, ProcessId, UserId};
        let (dispatcher, _emitter, pane) = started_dispatcher(Vec::new());
        let identity = PeerIdentity {
            user_id: UserId(i64::from(nix::unistd::getuid().as_raw())),
            process_id: ProcessId(i64::from(std::process::id())),
        };
        let binding = PeerBinding {
            peer_id: PeerId("observer".into()),
            peer_identity: identity.clone(),
        };
        let configure = |binding: PeerBinding| {
            assert!(matches!(
                dispatcher
                    .configuration
                    .configure(Set::Peer(binding), || Ok(())),
                core_meta_capsule_nexus::Output::Configured(_)
            ));
        };
        configure(binding.clone());
        let (peer_id, generation) = dispatcher
            .configuration
            .peer_for(&shared_translator::Caller {
                user_id: identity.user_id,
                process_id: identity.process_id,
            })
            .expect("the peer is bound");
        let mut client = dispatcher.subscribe_as(
            PublicAuthority::Peer {
                peer_id,
                generation,
            },
            identity.user_id,
            pane.session.clone(),
            test_configuration(),
        );
        client
            .set_read_timeout(Some(Duration::from_millis(500)))
            .expect("timeout");
        let _ = read_frame(&mut client);
        configure(binding);
        assert!(matches!(
            dispatcher
                .configuration
                .configure(Set::RemovePeer(PeerId("observer".into())), || Ok(())),
            core_meta_capsule_nexus::Output::Configured(_)
        ));
        assert!(matches!(
            dispatcher.dispatch(
                signal_capsule_nexus::Input::Close(pane.clone()),
                test_configuration(),
            ),
            signal_capsule_nexus::Output::Closed(signal_capsule_nexus::Outcome::Done)
        ));
        assert_eq!(
            read_frame(&mut client),
            changed(&pane, signal_capsule_nexus::State::Dead)
        );
    }

    fn public_query(
        session: &str,
        caller: &shared_translator::Caller,
    ) -> capsule_nexus_wire::public_call::Input {
        capsule_nexus_wire::public_call::Input::Call(capsule_nexus_wire::public_call::Call_Data {
            caller: caller.clone(),
            public_input: capsule_nexus_wire::public_payload::Input(
                signal_capsule_nexus::Input::List(signal_capsule_nexus::Session(session.into())),
            ),
        })
    }

    #[test]
    fn a_public_connection_greets_once_then_answers_and_ends() {
        use capsule_nexus_wire::public_call::{Input, Output};
        use nexus_querying::{Patience, Querying, QueryingConnection};
        use signal::Delivery;
        let (dispatcher, _emitter, pane) = started_dispatcher(Vec::new());
        let (server, client) = std::os::unix::net::UnixStream::pair().expect("pair");
        let caller = capsule_nexus_wire::frame::peer_caller(&client).expect("caller");
        test_runtime().spawn(PublicConnection::serve(
            server,
            PublicAuthority::Translator,
            dispatcher.clone(),
            test_configuration(),
        ));
        let mut querying = QueryingConnection::<Input, Output>::greeted(
            client,
            Patience::Progress(Duration::from_millis(500)),
            signal::FrameCapacity::from(4096),
        )
        .expect("greeted");
        querying
            .open(public_query(&pane.session.0, &caller))
            .expect("open");
        match querying.delivery().expect("answer") {
            Some(Delivery::Answer(Output::Answered(output))) => assert!(matches!(
                output.0,
                signal_capsule_nexus::Output::Listed(signal_capsule_nexus::Outcome::Listed(ref known)) if known.len() == 1
            )),
            other => panic!("expected answer, got {other:?}"),
        }
        assert_eq!(
            querying.delivery().expect("end"),
            Some(Delivery::End(signal::Conclusion::Completed))
        );
    }

    #[test]
    fn an_exchange_opened_before_the_greeting_ends_the_connection() {
        use signal::{Delivery, Dispatch, ExchangeFault};
        let (dispatcher, _emitter, _pane) = started_dispatcher(Vec::new());
        let (server, client) = std::os::unix::net::UnixStream::pair().expect("pair");
        let caller = capsule_nexus_wire::frame::peer_caller(&client).expect("caller");
        test_runtime().spawn(PublicConnection::serve(
            server,
            PublicAuthority::Translator,
            dispatcher.clone(),
            test_configuration(),
        ));
        let capacity = signal::FrameCapacity::from(4096);
        nexus_exchange::ValueWriting::write_value(
            &client,
            &Dispatch::Query(public_query("any", &caller)),
            Duration::from_millis(500),
            capacity,
        )
        .expect("open");
        let mut reading = client.try_clone().expect("reading");
        reading
            .set_read_timeout(Some(Duration::from_millis(500)))
            .expect("timeout");
        let body = nexus_exchange::EndingFrameReading::read_frame_or_end(&mut reading, capacity)
            .expect("frame")
            .expect("an ending");
        assert_eq!(
            nexus_exchange::ValueRestoring::restored::<
                Delivery<capsule_nexus_wire::public_call::Output>,
            >(body)
            .expect("delivery"),
            Delivery::End(signal::Conclusion::Faulted(ExchangeFault::GreetingExpected))
        );
        assert!(
            nexus_exchange::EndingFrameReading::read_frame_or_end(&mut reading, capacity)
                .expect("the end of the connection")
                .is_none()
        );
    }

    /// The binary caller sees the ordinary contract's output and then a completed
    /// exchange, not a disconnected socket or a generic transport refusal.
    fn one_answer(
        dispatcher: &Dispatcher,
        query: signal_capsule_nexus::Input,
        authority: impl FnOnce(&shared_translator::Caller) -> PublicAuthority,
    ) -> signal_capsule_nexus::Output {
        use capsule_nexus_wire::public_call::{Call_Data, Input, Output};
        use nexus_querying::{Patience, Querying, QueryingConnection};
        let (server, client) = std::os::unix::net::UnixStream::pair().unwrap();
        let caller = capsule_nexus_wire::frame::peer_caller(&client).unwrap();
        test_runtime().spawn(PublicConnection::serve(
            server,
            authority(&caller),
            dispatcher.clone(),
            test_configuration(),
        ));
        let mut connection = QueryingConnection::<Input, Output>::greeted(
            client,
            Patience::Progress(Duration::from_secs(1)),
            signal::FrameCapacity::from(4096),
        )
        .unwrap();
        connection
            .open(Input::Call(Call_Data {
                caller,
                public_input: capsule_nexus_wire::public_payload::Input(query),
            }))
            .unwrap();
        let Some(signal::Delivery::Answer(Output::Answered(answer))) =
            connection.delivery().unwrap()
        else {
            panic!("expected one typed answer")
        };
        assert_eq!(
            connection.delivery().unwrap(),
            Some(signal::Delivery::End(signal::Conclusion::Completed))
        );
        answer.0
    }

    #[test]
    fn an_unbound_peer_observes_the_session_but_cannot_create_or_list_owned_panes() {
        use signal_capsule_nexus::{Input, Output, Root, Session, Workspace};
        let emitter = Arc::new(CountingEmitter(std::sync::atomic::AtomicUsize::new(0)));
        let dispatcher = Dispatcher::with_emitter(&test_paths(), emitter.clone());
        let session = Session("unbound".into());
        for input in [
            Input::Create(Workspace {
                session: session.clone(),
                root: Root("/tmp".into()),
                variable_vector: vec![],
            }),
            Input::List(session.clone()),
        ] {
            assert_eq!(
                one_answer(&dispatcher, input, |caller| dispatcher
                    .configuration
                    .peer(caller)),
                Output::UnboundPeer
            );
        }
        assert_eq!(emitter.0.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(dispatcher.subscription_source_count(), 0);

        // Session observation is not an owner operation: an unbound observer
        // receives the session stream without a peer binding.
        let mut observer = dispatcher.subscribe_as(
            PublicAuthority::Unbound,
            shared_translator::UserId(i64::from(nix::unistd::getuid().as_raw())),
            session,
            test_configuration(),
        );
        observer
            .set_read_timeout(Some(std::time::Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(read_frame(&mut observer), opened(Vec::new()));
    }

    struct LostEmission(Unobserved);

    impl ExternalEmitter for LostEmission {
        fn emit(
            &self,
            _: &ReadyCoreConfiguration,
            _: emission_capsule_nexus::Herdr,
        ) -> EmissionResult {
            Err(self.0.clone())
        }
    }

    #[test]
    fn an_unobserved_creation_reports_the_original_phase_on_the_public_socket() {
        use signal_capsule_nexus::{Input, Output, Root, Session, Workspace};
        for reason in [
            Unobserved::Unsubmitted,
            Unobserved::Rejected(nexus::Rejection::Undecodable),
            Unobserved::Unanswered,
        ] {
            let dispatcher =
                Dispatcher::with_emitter(&test_paths(), Arc::new(LostEmission(reason.clone())));
            let input = Input::Create(Workspace {
                session: Session("lost".into()),
                root: Root("/tmp".into()),
                variable_vector: vec![],
            });
            assert_eq!(
                one_answer(&dispatcher, input, |_| PublicAuthority::Translator),
                Output::Unobserved(reason)
            );
        }
    }

    /// The meta surface as the daemon's main builds it: a Bootstrap bound in
    /// a prepared place of its own and a Dispatcher on its configuration
    /// store, here with a stand-in for herdr.
    struct MetaFixture {
        surface: Arc<MetaSurface>,
        directory: std::path::PathBuf,
    }

    impl MetaFixture {
        /// A Nexus that awaits its settings.
        fn new(name: &str, emitter: Arc<dyn ExternalEmitter>) -> Self {
            use shared_translator::placement::{Place, PlaceName, Preparable, Runtime, State};
            let directory =
                std::env::temp_dir().join(format!("capsule-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&directory);
            let place = Place {
                place_name: PlaceName("meta-test".into()),
                runtime: Runtime(directory.join("run").to_string_lossy().into_owned()),
                state: State(directory.join("state").to_string_lossy().into_owned()),
            };
            place.prepare_for_start().expect("the place is prepared");
            let bootstrap = Arc::new(
                Bootstrap::bind(
                    &place,
                    capsule_nexus_wire::ValidAdmission {
                        deadline: Duration::from_millis(500),
                        frame_capacity: 4096,
                        retry_delay: Duration::from_millis(5),
                    },
                    shared_translator::PeerIdentity {
                        user_id: shared_translator::UserId(i64::from(
                            nix::unistd::getuid().as_raw(),
                        )),
                        process_id: shared_translator::ProcessId(i64::from(std::process::id())),
                    },
                )
                .expect("the Nexus binds its meta socket"),
            );
            let mut dispatcher = Dispatcher::new(
                bootstrap.paths(),
                bootstrap.configuration_store(),
                signal_capsule_nexus::InstanceId("test-instance".into()),
                test_runtime().handle().clone(),
            );
            dispatcher.emitter = emitter;
            Self {
                surface: Arc::new(MetaSurface::new(bootstrap, dispatcher)),
                directory,
            }
        }

        /// A ready Nexus whose stand-in herdr makes and lists `pane`.
        fn ready(pane: &signal_capsule_nexus::Pane) -> Self {
            let fixture = Self::new(&pane.session.0, herdr_of(pane));
            fixture.make_ready();
            fixture
        }

        /// Sets, on the meta surface, every setting the Nexus awaits, with
        /// the timings of [`test_configuration`]: the last one makes it
        /// ready. The text budget is not among them: it bounds nothing yet
        /// and is not awaited.
        fn make_ready(&self) {
            use core_meta_capsule_nexus::{Input, Output};
            use meta_signal_capsule_nexus::{ByteLimit, PathValue, Readiness, Set, Timeout};
            let readiness = [
                Set::HerdrPath(PathValue("/test/herdr".into())),
                Set::CallTimeout(Timeout(15)),
                Set::OutputLimit(ByteLimit(4096)),
                Set::StartTimeout(Timeout(20)),
                Set::Polling(Timeout(10)),
                Set::FrameCapacity(ByteLimit(4096)),
                Set::TransportTimeout(Timeout(30)),
                Set::SubscriberCapacity(8),
            ]
            .map(
                |set| match self.call(another_login(), Input::Configure(set)) {
                    Output::Configured(configured) => configured.readiness,
                    refusal => panic!("a setting is refused: {refusal:?}"),
                },
            );
            assert_eq!(readiness.last(), Some(&Readiness::Ready));
        }

        /// `pane`, created and started on the ordinary surface by `owner`.
        fn started_by(
            &self,
            owner: shared_translator::Principal,
            pane: &signal_capsule_nexus::Pane,
        ) {
            use signal_capsule_nexus::{Input, Outcome, Output, Start_Data};
            let dispatcher = &self.surface.dispatcher;
            assert_eq!(
                dispatcher
                    .dispatch_as(
                        owner.clone(),
                        Input::Create(workspace_of(pane)),
                        test_configuration()
                    )
                    .answered(),
                Some(Output::Created(Outcome::Created(pane.clone())))
            );
            assert_eq!(
                dispatcher
                    .dispatch_as(
                        owner,
                        Input::Start(Start_Data {
                            pane: pane.clone(),
                            command: probe_command(),
                            label: signal_capsule_nexus::Label("flow".into()),
                        }),
                        test_configuration()
                    )
                    .answered(),
                Some(Output::Started(Outcome::Done))
            );
        }

        /// One meta call whose envelope carries the login `user_id`,
        /// answered once.
        fn call(
            &self,
            user_id: shared_translator::UserId,
            input: core_meta_capsule_nexus::Input,
        ) -> core_meta_capsule_nexus::Output {
            use capsule_nexus_wire::meta_call::{Call_Data, Input, Output};
            let reply = self.surface.answer(Input::Call(Call_Data {
                caller: shared_translator::Caller {
                    user_id,
                    process_id: shared_translator::ProcessId(i64::from(std::process::id())),
                },
                meta_input: capsule_nexus_wire::meta_payload::Input(input),
            }));
            match reply {
                Reply::Once(Output::Answered(output)) => output.0,
                Reply::Once(other) => panic!("the meta call is answered, got {other:?}"),
                Reply::Subscribed(_) => panic!("the meta call opened a stream"),
            }
        }

        /// A greeted meta connection whose exchange is a Subscribe of
        /// `session`, served as the meta socket serves it; the client end,
        /// with the greeting read.
        fn subscribe(
            &self,
            session: signal_capsule_nexus::Session,
        ) -> std::os::unix::net::UnixStream {
            use capsule_nexus_wire::meta_call::{Call_Data, Input, Output};
            use nexus_querying::{Patience, Querying, QueryingConnection};
            use nexus_serving::MetaServing;
            let (server, client) = std::os::unix::net::UnixStream::pair().expect("pair");
            let caller = capsule_nexus_wire::frame::peer_caller(&client).expect("caller");
            test_runtime().spawn(MetaConnection::serve(
                server,
                Arc::clone(&self.surface),
                self.surface.bootstrap.admission(),
            ));
            let mut querying = QueryingConnection::<Input, Output>::greeted(
                client.try_clone().expect("clone"),
                Patience::Progress(Duration::from_millis(500)),
                signal::FrameCapacity::from(4096),
            )
            .expect("greeted");
            querying
                .open(Input::Call(Call_Data {
                    caller,
                    meta_input: capsule_nexus_wire::meta_payload::Input(
                        core_meta_capsule_nexus::Input::Subscribe(session),
                    ),
                }))
                .expect("subscribe");
            client
        }
    }

    impl Drop for MetaFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }

    /// A stand-in herdr that makes and lists `pane`.
    fn herdr_of(pane: &signal_capsule_nexus::Pane) -> Arc<SubscriptionEmitter> {
        Arc::new(SubscriptionEmitter {
            pane: pane.clone(),
            listings: std::sync::Mutex::new(std::collections::VecDeque::new()),
            list_count: std::sync::atomic::AtomicUsize::new(0),
            list_start_timeouts: std::sync::Mutex::new(Vec::new()),
            close_outcome: std::sync::Mutex::new(None),
        })
    }

    fn workspace_of(pane: &signal_capsule_nexus::Pane) -> signal_capsule_nexus::Workspace {
        signal_capsule_nexus::Workspace {
            session: pane.session.clone(),
            root: signal_capsule_nexus::Root("/tmp".into()),
            variable_vector: Vec::new(),
        }
    }

    fn probe_command() -> signal_capsule_nexus::Command {
        signal_capsule_nexus::Command {
            agent_name: signal_capsule_nexus::AgentName("probe".into()),
            agent_kind: signal_capsule_nexus::AgentKind::Codex,
            executable: signal_capsule_nexus::Executable::Explicit(signal_capsule_nexus::Program(
                "/bin/true".into(),
            )),
            string_vector: Vec::new(),
        }
    }

    fn prompt_of(pane: &signal_capsule_nexus::Pane) -> signal_capsule_nexus::Prompt_Data {
        signal_capsule_nexus::Prompt_Data {
            pane: pane.clone(),
            text: signal_capsule_nexus::Text("hello".into()),
        }
    }

    /// A login that is not this process's: it owns nothing this process's
    /// login made.
    fn another_login() -> shared_translator::UserId {
        shared_translator::UserId(i64::from(nix::unistd::getuid().as_raw()) + 1)
    }

    /// The next frame of a meta subscription.
    fn read_meta_frame(stream: &mut std::os::unix::net::UnixStream) -> Frame {
        use capsule_nexus_wire::meta_call::Output;
        use signal::{FrameReading, Restorable, Signal};
        let body = stream
            .read_frame(signal::FrameCapacity::from(4096))
            .expect("subscription frame");
        match Signal::<signal::Delivery<Output>>::from(Vec::from(body))
            .restore()
            .expect("typed delivery")
        {
            signal::Delivery::Answer(Output::Answered(output)) => match output.0 {
                core_meta_capsule_nexus::Output::Subscribed(frame) => frame,
                other => panic!("a meta subscription answers with its frames, got {other:?}"),
            },
            other => panic!("a meta subscription answers on its exchange, got {other:?}"),
        }
    }

    /// Before the Nexus is ready there is no herdr to call: every pane input
    /// of the meta surface is answered Unobserved.Unsubmitted and nothing is
    /// emitted. The last setting makes it ready, and the same calls are
    /// attempted.
    #[test]
    fn a_meta_pane_call_before_the_nexus_is_ready_is_unobserved_and_unsubmitted() {
        use core_meta_capsule_nexus::{Input, Output, Press_Data, Prompt_Data, Start_Data};
        use signal_capsule_nexus::Outcome;
        let pane = pane_for("unready", "pane");
        let emitter = Arc::new(CountingEmitter(std::sync::atomic::AtomicUsize::new(0)));
        let fixture = MetaFixture::new("unready", emitter.clone());
        let root = another_login();
        for input in [
            Input::Create(workspace_of(&pane)),
            Input::Start(Start_Data {
                pane: pane.clone(),
                command: probe_command(),
                label: signal_capsule_nexus::Label("flow".into()),
            }),
            Input::Prompt(Prompt_Data {
                pane: pane.clone(),
                text: signal_capsule_nexus::Text("hello".into()),
            }),
            Input::Press(Press_Data {
                pane: pane.clone(),
                keys: signal_capsule_nexus::Keys(vec!["Enter".into()]),
            }),
            Input::Close(pane.clone()),
            Input::List(pane.session.clone()),
            Input::Subscribe(pane.session.clone()),
        ] {
            assert_eq!(
                fixture.call(root, input.clone()),
                Output::Unobserved(Unobserved::Unsubmitted),
                "{input:?}"
            );
        }
        assert_eq!(
            emitter.0.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "an unsubmitted call emits nothing"
        );
        fixture.make_ready();
        assert_eq!(
            fixture.call(root, Input::Close(pane.clone())),
            Output::Closed(Outcome::Unknown(pane.clone()))
        );
        assert_eq!(
            fixture.call(root, Input::List(pane.session.clone())),
            Output::Listed(Outcome::Listed(Vec::new()))
        );
    }

    /// The meta surface acts on any pane: a pane another owner made is
    /// unknown to this login on the ordinary surface, and the root prompts,
    /// presses, starts, lists and closes it, no owner compared.
    #[test]
    fn the_root_acts_on_a_pane_whoever_owns_it() {
        use core_meta_capsule_nexus::{Input, Output, Press_Data, Prompt_Data, Start_Data};
        use signal_capsule_nexus::Outcome;
        let pane = pane_for("root", "pane");
        let fixture = MetaFixture::ready(&pane);
        fixture.started_by(
            shared_translator::Principal::Peer(shared_translator::PeerId("owner".into())),
            &pane,
        );
        assert_eq!(
            fixture
                .surface
                .dispatcher
                .dispatch_as(
                    login(),
                    signal_capsule_nexus::Input::Prompt(prompt_of(&pane)),
                    test_configuration(),
                )
                .answered(),
            Some(signal_capsule_nexus::Output::Prompted(Outcome::Unknown(
                pane.clone()
            ))),
            "the ordinary surface acts only on the panes its caller owns"
        );
        let root = another_login();
        assert_eq!(
            fixture.call(
                root,
                Input::Prompt(Prompt_Data {
                    pane: pane.clone(),
                    text: signal_capsule_nexus::Text("hello".into()),
                })
            ),
            Output::Prompted(Outcome::Done)
        );
        assert_eq!(
            fixture.call(
                root,
                Input::Press(Press_Data {
                    pane: pane.clone(),
                    keys: signal_capsule_nexus::Keys(vec!["Enter".into()]),
                })
            ),
            Output::Pressed(Outcome::Done)
        );
        assert_eq!(
            fixture.call(
                root,
                Input::Start(Start_Data {
                    pane: pane.clone(),
                    command: probe_command(),
                    label: signal_capsule_nexus::Label("flow".into()),
                })
            ),
            Output::Started(Outcome::Done)
        );
        let Output::Listed(Outcome::Listed(listed)) =
            fixture.call(root, Input::List(pane.session.clone()))
        else {
            panic!("the root's List is answered with a listing");
        };
        assert_eq!(
            listed.iter().map(|known| &known.pane).collect::<Vec<_>>(),
            [&pane],
            "the root lists a pane another owns"
        );
        assert_eq!(
            fixture.call(root, Input::Close(pane.clone())),
            Output::Closed(Outcome::Done)
        );
        let unrecorded = pane_for("root", "none");
        assert_eq!(
            fixture.call(root, Input::Close(unrecorded.clone())),
            Output::Closed(Outcome::Unknown(unrecorded)),
            "a pane the Capsule holds no record of is unknown to the root too"
        );
    }

    /// A pane the root creates is recorded under the login its envelope
    /// carries: on the ordinary surface that login owns it, and no other
    /// does.
    #[test]
    fn a_meta_create_records_the_pane_under_the_envelope_callers_login() {
        use core_meta_capsule_nexus::{Input, Output};
        use signal_capsule_nexus::Outcome;
        let pane = pane_for("create", "pane");
        let fixture = MetaFixture::ready(&pane);
        let creator = another_login();
        assert_eq!(
            fixture.call(creator, Input::Create(workspace_of(&pane))),
            Output::Created(Outcome::Created(pane.clone()))
        );
        let dispatcher = &fixture.surface.dispatcher;
        assert_eq!(
            dispatcher
                .dispatch_as(
                    login(),
                    signal_capsule_nexus::Input::Prompt(prompt_of(&pane)),
                    test_configuration()
                )
                .answered(),
            Some(signal_capsule_nexus::Output::Prompted(Outcome::Unknown(
                pane.clone()
            ))),
            "another login does not own it"
        );
        assert_eq!(
            dispatcher
                .dispatch_as(
                    shared_translator::Principal::Login(creator),
                    signal_capsule_nexus::Input::Prompt(prompt_of(&pane)),
                    test_configuration()
                )
                .answered(),
            Some(signal_capsule_nexus::Output::Prompted(Outcome::Done)),
            "the login the envelope carried owns it"
        );
    }

    /// A meta Subscribe opens the session's stream and follows it: a change
    /// the root makes reaches it.
    #[test]
    fn a_meta_subscribe_opens_the_sessions_stream_and_follows_it() {
        use core_meta_capsule_nexus::{Input, Output};
        use signal_capsule_nexus::{Outcome, State};
        let pane = pane_for("stream", "pane");
        let fixture = MetaFixture::ready(&pane);
        fixture.started_by(
            shared_translator::Principal::Peer(shared_translator::PeerId("owner".into())),
            &pane,
        );
        let mut client = fixture.subscribe(pane.session.clone());
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("timeout");
        assert_eq!(
            read_meta_frame(&mut client),
            opened(vec![known(&pane, Some("flow"), State::Busy)])
        );
        assert_eq!(
            fixture.call(another_login(), Input::Close(pane.clone())),
            Output::Closed(Outcome::Done)
        );
        assert_eq!(read_meta_frame(&mut client), changed(&pane, State::Dead));
    }
}
