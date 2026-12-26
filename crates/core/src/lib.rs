//! Pure Capsule Nexus state transitions.
//!
//! The proof-of-concept Memory is deliberately process-lifetime and
//! nondurable. External execution and textualization live outside this crate.
//!
//! The Core also holds what a session's subscribers see: one
//! [`nexus::Publisher`] per session that has a subscriber, its state the
//! session's panes that are not Dead. A change is the pane whole, its
//! [`Known`]: it is published by the operation that made it, once Memory
//! answers that it succeeded, and only when the Known moved. A Configure of
//! the subscriber capacity resizes every session's Publisher.

pub mod generated;

pub use generated::operation::Operation;

use emission_capsule_nexus::PaneObservation;
use generated::memory::{Answer, OwnedPane, PendingCreation};
use nexus::{Capacity, Publisher, Publishing, Reached};
use signal_capsule_nexus::{
    Attempt, Command, CreationId, Keys, Known, Label, MatrixRefusal, ObservedEffect, Outcome,
    Owner, Pane, Panes, Refusal, Session, State, StorePhase, StoreRefusal, Text,
};
use std::collections::{HashMap, HashSet};

/// The panes a listing may not reconcile because they changed after the
/// listing was captured: Memory leaves each one's record as it stands, whole,
/// and does not count it absent from the listing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Protected(pub HashSet<Pane>);

impl Protected {
    pub fn holds(&self, pane: &Pane) -> bool {
        self.0.contains(pane)
    }
}

/// A caller as the owner of the panes it creates: a text caller owns by its
/// login, a signal peer by its Peer entry. The owner is kept in the pane's
/// record, so whose a pane is is read from Memory.
pub trait Owning {
    fn owner(&self) -> Owner;
}

impl Owning for translator::Principal {
    fn owner(&self) -> Owner {
        match self {
            translator::Principal::UserId(user_id) => {
                Owner::UserId(signal_capsule_nexus::UserId(user_id.0))
            }
            translator::Principal::PeerId(peer_id) => {
                Owner::PeerId(signal_capsule_nexus::PeerId(peer_id.0.clone()))
            }
        }
    }
}

/// Whose panes a call reaches. The ordinary surface acts only on the panes
/// its caller owns; the meta surface, the root of the Nexus, acts on any
/// pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// The panes this owner owns.
    Owned(Owner),
    /// Every pane, whoever owns it.
    Every,
}

impl Reach {
    /// Whether a pane `owner` owns is within reach.
    pub fn holds(&self, owner: &Owner) -> bool {
        match self {
            Self::Owned(own) => own == owner,
            Self::Every => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExternalResult<T> {
    Succeeded(T),
    Refused(Refusal),
    Unobserved(nexus::Unobserved),
    Uncertain,
}

pub type Completion = Result<Outcome, nexus::Unobserved>;

pub trait Memory {
    fn owned(&self, pane: &Pane) -> Result<Option<OwnedPane>, MatrixRefusal>;
    fn owned_in_session(&self, session: &Session) -> Result<Vec<OwnedPane>, MatrixRefusal>;
    /// The session's panes as a listing reconciles them: each pane's Known
    /// after the reconciliation, its state as observed and its attempt
    /// settled; a protected pane's Known is its record as it stands.
    /// [`Memory::reconcile_listing`] stores exactly these.
    fn project_listing(
        &self,
        session: &Session,
        observed: &[PaneObservation],
        protected: &Protected,
    ) -> Result<Vec<Known>, MatrixRefusal>;
    fn store_owned(&mut self, pane: OwnedPane) -> Answer;
    fn close_owned(&mut self, pane: &Pane) -> Answer;
    fn store_attempt(&mut self, pane: &Pane, attempt: Attempt) -> Answer;
    fn reconcile_listing(
        &mut self,
        session: &Session,
        observed: &[PaneObservation],
        protected: &Protected,
    ) -> Answer;
    fn pending(&self, creation_id: &CreationId) -> Result<Option<PendingCreation>, MatrixRefusal>;
    fn pending_in_session(&self, session: &Session) -> Result<Vec<PendingCreation>, MatrixRefusal>;
    fn store_pending(&mut self, pending: PendingCreation) -> Answer;
    fn finish_created(&mut self, creation_id: &CreationId, pane: Pane) -> Answer;
    fn discard_pending(&mut self, creation_id: &CreationId) -> Answer;
}

#[derive(Default)]
pub struct InMemory {
    panes: HashMap<Pane, OwnedPane>,
    pending: HashMap<CreationId, PendingCreation>,
}

impl InMemory {
    fn project_listing(
        &self,
        session: &Session,
        observed: &[PaneObservation],
        protected: &Protected,
    ) -> Vec<Known> {
        let by_pane: HashMap<&Pane, &PaneObservation> =
            observed.iter().map(|seen| (&seen.pane, seen)).collect();
        self.panes
            .values()
            .filter(|owned| &owned.pane.session == session)
            .map(|owned| {
                if protected.holds(&owned.pane) {
                    return Known::from(owned);
                }
                Known {
                    pane: owned.pane.clone(),
                    label_option: owned.label_option.clone(),
                    state: reconciled_state(owned, by_pane.get(&owned.pane).copied()),
                    // The listing settles every attempt.
                    attempt: Attempt::Settled,
                }
            })
            .collect()
    }
}

impl Memory for InMemory {
    fn owned(&self, pane: &Pane) -> Result<Option<OwnedPane>, MatrixRefusal> {
        Ok(self.panes.get(pane).cloned())
    }

    fn owned_in_session(&self, session: &Session) -> Result<Vec<OwnedPane>, MatrixRefusal> {
        Ok(self
            .panes
            .values()
            .filter(|owned| &owned.pane.session == session)
            .cloned()
            .collect())
    }

    fn project_listing(
        &self,
        session: &Session,
        observed: &[PaneObservation],
        protected: &Protected,
    ) -> Result<Vec<Known>, MatrixRefusal> {
        Ok(self.project_listing(session, observed, protected))
    }

    fn store_owned(&mut self, pane: OwnedPane) -> Answer {
        self.panes.insert(pane.pane.clone(), pane);
        Answer::Succeeded
    }

    fn close_owned(&mut self, pane: &Pane) -> Answer {
        self.panes.remove(pane);
        Answer::Succeeded
    }

    fn store_attempt(&mut self, pane: &Pane, attempt: Attempt) -> Answer {
        if let Some(owned) = self.panes.get_mut(pane) {
            owned.attempt = attempt;
            Answer::Succeeded
        } else {
            Answer::MatrixRefusal(MatrixRefusal(signal_capsule_nexus::Message(
                "attempt target is not owned".into(),
            )))
        }
    }

    fn reconcile_listing(
        &mut self,
        session: &Session,
        observed: &[PaneObservation],
        protected: &Protected,
    ) -> Answer {
        for known in self.project_listing(session, observed, protected) {
            if protected.holds(&known.pane) {
                continue;
            }
            if let Some(owned) = self.panes.get_mut(&known.pane) {
                owned.state = known.state;
                owned.attempt = known.attempt;
            }
        }
        Answer::Succeeded
    }

    fn pending(&self, creation_id: &CreationId) -> Result<Option<PendingCreation>, MatrixRefusal> {
        Ok(self.pending.get(creation_id).cloned())
    }

    fn pending_in_session(&self, session: &Session) -> Result<Vec<PendingCreation>, MatrixRefusal> {
        Ok(self
            .pending
            .values()
            .filter(|pending| &pending.workspace.session == session)
            .cloned()
            .collect())
    }

    fn store_pending(&mut self, pending: PendingCreation) -> Answer {
        if self.pending.contains_key(&pending.creation_id) {
            return Answer::MatrixRefusal(MatrixRefusal(signal_capsule_nexus::Message(
                "creation identifier is already pending".into(),
            )));
        }
        self.pending.insert(pending.creation_id.clone(), pending);
        Answer::Succeeded
    }

    fn finish_created(&mut self, creation_id: &CreationId, pane: Pane) -> Answer {
        let Some(pending) = self.pending.get(creation_id).cloned() else {
            return Answer::MatrixRefusal(MatrixRefusal(signal_capsule_nexus::Message(
                "creation identifier is not pending".into(),
            )));
        };
        if self.panes.contains_key(&pane) {
            return Answer::MatrixRefusal(MatrixRefusal(signal_capsule_nexus::Message(
                "created pane is already owned".into(),
            )));
        }
        self.pending.remove(creation_id);
        self.panes.insert(
            pane.clone(),
            OwnedPane {
                owner: pending.principal.owner(),
                pane,
                workspace: pending.workspace,
                label_option: None,
                state: State::Open,
                attempt: Attempt::Settled,
            },
        );
        Answer::Succeeded
    }

    fn discard_pending(&mut self, creation_id: &CreationId) -> Answer {
        if self.pending.remove(creation_id).is_some() {
            Answer::Succeeded
        } else {
            Answer::MatrixRefusal(MatrixRefusal(signal_capsule_nexus::Message(
                "creation identifier is not pending".into(),
            )))
        }
    }
}

fn reconciled_state(owned: &OwnedPane, seen: Option<&PaneObservation>) -> State {
    match seen {
        None => State::Dead,
        Some(seen)
            if seen.state == State::Open
                && matches!(owned.state, State::Busy | State::Idle | State::Dead) =>
        {
            State::Dead
        }
        Some(seen) => seen.state.clone(),
    }
}

/// An owned pane as a subscriber sees it.
impl From<&OwnedPane> for Known {
    fn from(owned: &OwnedPane) -> Self {
        Known {
            pane: owned.pane.clone(),
            label_option: owned.label_option.clone(),
            state: owned.state.clone(),
            attempt: owned.attempt.clone(),
        }
    }
}

pub struct Core<M> {
    memory: M,
    publications: HashMap<Session, Publication>,
}

/// A session's subscription: its Publisher, the streams open on it, and the
/// end of the feed that observes the session for it, sent when the last
/// stream is dropped.
struct Publication {
    publisher: Publisher<Panes, Known>,
    streams: usize,
    feed: tokio::sync::oneshot::Sender<()>,
}

/// One stream opened on a session's Publisher. A stream that made the
/// Publisher carries the feed's end: it resolves when the publication is
/// dropped with its last stream.
pub struct Subscription {
    pub stream: signal::Stream<Panes, Known>,
    pub feed: Option<tokio::sync::oneshot::Receiver<()>>,
}

impl<M> Core<M> {
    pub fn new(memory: M) -> Self {
        Self {
            memory,
            publications: HashMap::new(),
        }
    }

    pub fn memory(&self) -> &M {
        &self.memory
    }

    /// One stream of the session ended; the last takes the Publisher, and the
    /// feed's end, with it.
    pub fn unsubscribe(&mut self, session: &Session) {
        let Some(publication) = self.publications.get_mut(session) else {
            return;
        };
        publication.streams = publication.streams.saturating_sub(1);
        if publication.streams > 0 {
            return;
        }
        if let Some(Publication { feed, .. }) = self.publications.remove(session) {
            let _ = feed.send(());
        }
    }

    /// How many sessions have a Publisher.
    pub fn publication_count(&self) -> usize {
        self.publications.len()
    }

    /// Moves every session's Publisher to the capacity; each open stream
    /// follows it. Yields the streams moved, across every session.
    pub fn resize(&mut self, capacity: Capacity) -> Reached {
        Reached(
            self.publications
                .values_mut()
                .map(|publication| {
                    publication
                        .publisher
                        .resize(capacity)
                        .expect("the configured subscriber capacity is validated positive")
                        .0
                })
                .sum(),
        )
    }

    /// Hands the pane whole to the session's subscribers when its Known
    /// moved: a pane is told Dead once, and a pane first seen Dead is not told.
    fn publish(&self, before: Option<&Known>, after: Known) {
        let moved = match before {
            Some(before) => *before != after,
            None => after.state != State::Dead,
        };
        if !moved {
            return;
        }
        if let Some(publication) = self.publications.get(&after.pane.session) {
            publication.publisher.publish(after);
        }
    }
}

impl<M: Memory> Core<M> {
    pub fn prepare_creation(&mut self, pending: PendingCreation) -> Result<(), Outcome> {
        match self.memory.store_pending(pending) {
            Answer::Succeeded => Ok(()),
            Answer::MatrixRefusal(refusal) => {
                Err(store_refused(refusal, StorePhase::BeforeEmission))
            }
        }
    }

    pub fn create(
        &mut self,
        creation_id: CreationId,
        external: ExternalResult<Pane>,
    ) -> Completion {
        match external {
            ExternalResult::Succeeded(pane) => {
                match self.memory.finish_created(&creation_id, pane.clone()) {
                    Answer::Succeeded => {
                        self.publish(
                            None,
                            Known {
                                pane: pane.clone(),
                                label_option: None,
                                state: State::Open,
                                attempt: Attempt::Settled,
                            },
                        );
                        Ok(Outcome::Pane(pane))
                    }
                    Answer::MatrixRefusal(refusal) => Ok(store_refused(
                        refusal,
                        StorePhase::ObservedEffect(ObservedEffect::Pane(pane)),
                    )),
                }
            }
            ExternalResult::Refused(refusal) => match self.memory.discard_pending(&creation_id) {
                Answer::Succeeded => Ok(Outcome::Refusal(refusal)),
                Answer::MatrixRefusal(matrix_refusal) => {
                    Ok(store_refused(matrix_refusal, StorePhase::Uncertain))
                }
            },
            ExternalResult::Unobserved(
                reason @ (nexus::Unobserved::Unsubmitted | nexus::Unobserved::Rejection(_)),
            ) => match self.memory.discard_pending(&creation_id) {
                Answer::Succeeded => Err(reason),
                Answer::MatrixRefusal(matrix_refusal) => {
                    Ok(store_refused(matrix_refusal, StorePhase::BeforeEmission))
                }
            },
            ExternalResult::Unobserved(reason @ nexus::Unobserved::Unanswered) => Err(reason),
            ExternalResult::Uncertain => Ok(Outcome::Uncertain),
        }
    }

    pub fn pending_in_session(&self, session: &Session) -> Result<Vec<PendingCreation>, Outcome> {
        self.memory
            .pending_in_session(session)
            .map_err(|refusal| store_refused(refusal, StorePhase::BeforeEmission))
    }

    pub fn start(
        &mut self,
        pane: Pane,
        _command: Command,
        label: Label,
        external: ExternalResult<State>,
    ) -> Completion {
        let mut owned = match self.require_owned(&pane) {
            Ok(owned) => owned,
            Err(outcome) => return Ok(outcome),
        };
        match external {
            ExternalResult::Succeeded(state) => {
                let before = Known::from(&owned);
                owned.label_option = Some(label);
                owned.state = state;
                owned.attempt = Attempt::Settled;
                let after = Known::from(&owned);
                match self.memory.store_owned(owned) {
                    Answer::Succeeded => {
                        self.publish(Some(&before), after);
                        Ok(Outcome::Done)
                    }
                    Answer::MatrixRefusal(refusal) => Ok(store_refused(
                        refusal,
                        StorePhase::ObservedEffect(ObservedEffect::Done),
                    )),
                }
            }
            ExternalResult::Refused(refusal) => Ok(Outcome::Refusal(refusal)),
            ExternalResult::Unobserved(reason) => self.complete_unobserved(&owned, reason),
            ExternalResult::Uncertain => Ok(self.retain_uncertain(&owned)),
        }
    }

    pub fn prompt(&mut self, pane: Pane, _text: Text, external: ExternalResult<()>) -> Completion {
        match self.require_owned(&pane) {
            Ok(owned) => self.finish_done(&owned, external),
            Err(outcome) => Ok(outcome),
        }
    }

    pub fn press(&mut self, pane: Pane, _keys: Keys, external: ExternalResult<()>) -> Completion {
        match self.require_owned(&pane) {
            Ok(owned) => self.finish_done(&owned, external),
            Err(outcome) => Ok(outcome),
        }
    }

    pub fn close(&mut self, pane: Pane, external: ExternalResult<()>) -> Completion {
        let owned = match self.require_owned(&pane) {
            Ok(owned) => owned,
            Err(outcome) => return Ok(outcome),
        };
        match external {
            ExternalResult::Succeeded(()) => match self.memory.close_owned(&pane) {
                Answer::Succeeded => {
                    let before = Known::from(&owned);
                    let after = Known {
                        state: State::Dead,
                        ..before.clone()
                    };
                    self.publish(Some(&before), after);
                    Ok(Outcome::Done)
                }
                Answer::MatrixRefusal(refusal) => Ok(store_refused(
                    refusal,
                    StorePhase::ObservedEffect(ObservedEffect::Done),
                )),
            },
            ExternalResult::Refused(refusal) => Ok(Outcome::Refusal(refusal)),
            ExternalResult::Unobserved(reason) => self.complete_unobserved(&owned, reason),
            ExternalResult::Uncertain => Ok(self.retain_uncertain(&owned)),
        }
    }

    pub fn list(
        &mut self,
        session: Session,
        protected: Protected,
        external: ExternalResult<Vec<PaneObservation>>,
    ) -> Completion {
        match external {
            ExternalResult::Succeeded(observed) => {
                let projected = match self.memory.project_listing(&session, &observed, &protected) {
                    Ok(projected) => projected,
                    Err(refusal) => {
                        return Ok(store_refused(
                            refusal,
                            StorePhase::ObservedEffect(ObservedEffect::Listed(Vec::new())),
                        ))
                    }
                };
                let before = match self.memory.owned_in_session(&session) {
                    Ok(owned) => owned
                        .iter()
                        .map(|owned| (owned.pane.clone(), Known::from(owned)))
                        .collect::<HashMap<_, _>>(),
                    Err(refusal) => {
                        return Ok(store_refused(
                            refusal,
                            StorePhase::ObservedEffect(ObservedEffect::Listed(projected)),
                        ))
                    }
                };
                match self
                    .memory
                    .reconcile_listing(&session, &observed, &protected)
                {
                    Answer::Succeeded => {
                        for known in &projected {
                            self.publish(before.get(&known.pane), known.clone());
                        }
                        Ok(Outcome::Listed(projected))
                    }
                    Answer::MatrixRefusal(refusal) => Ok(store_refused(
                        refusal,
                        StorePhase::ObservedEffect(ObservedEffect::Listed(projected)),
                    )),
                }
            }
            ExternalResult::Refused(refusal) => Ok(Outcome::Refusal(refusal)),
            ExternalResult::Unobserved(reason) => Err(reason),
            ExternalResult::Uncertain => Ok(Outcome::Uncertain),
        }
    }

    /// Opens a stream on the session's Publisher, making it at the session's
    /// first stream over the panes Memory holds there that are not Dead,
    /// whoever owns them. Opening changes nothing in Memory.
    pub fn subscribe(
        &mut self,
        session: &Session,
        capacity: Capacity,
    ) -> Result<Subscription, Outcome> {
        if let Some(publication) = self.publications.get_mut(session) {
            publication.streams += 1;
            return Ok(Subscription {
                stream: publication.publisher.open(),
                feed: None,
            });
        }
        let mut living = self
            .memory
            .owned_in_session(session)
            .map_err(|refusal| store_refused(refusal, StorePhase::BeforeEmission))?
            .into_iter()
            .filter(|owned| owned.state != State::Dead)
            .map(|owned| Known::from(&owned))
            .collect::<Vec<_>>();
        living.sort_by(|left, right| left.pane.pane_id.cmp(&right.pane.pane_id));
        let publisher = Publisher::create(Panes(living), capacity)
            .expect("the configured subscriber capacity is validated positive");
        let stream = publisher.open();
        let (feed, ended) = tokio::sync::oneshot::channel();
        self.publications.insert(
            session.clone(),
            Publication {
                publisher,
                streams: 1,
                feed,
            },
        );
        Ok(Subscription {
            stream,
            feed: Some(ended),
        })
    }

    fn require_owned(&self, pane: &Pane) -> Result<OwnedPane, Outcome> {
        match self.memory.owned(pane) {
            Ok(Some(owned)) => Ok(owned),
            Ok(None) => Err(Outcome::Unknown(pane.clone())),
            Err(refusal) => Err(store_refused(refusal, StorePhase::BeforeEmission)),
        }
    }

    /// Checks a pane before an external effect: it has a record, and its
    /// owner, as the record says, is within the caller's reach. A pane
    /// another owns is unknown to an owner. Callers keep their own
    /// reservation beside this Core while the effect is in flight.
    pub fn preflight(&self, pane: &Pane, reach: &Reach) -> Result<(), Outcome> {
        match self.require_owned(pane)? {
            owned if reach.holds(&owned.owner) => Ok(()),
            _ => Err(Outcome::Unknown(pane.clone())),
        }
    }

    /// Returns whether a session has any owned panes. An empty owned set is a
    /// complete local List result and owes no external observation.
    pub fn preflight_session(&self, session: &Session) -> Result<bool, Outcome> {
        match self.memory.owned_in_session(session) {
            Ok(owned) => Ok(!owned.is_empty()),
            Err(refusal) => Err(store_refused(refusal, StorePhase::BeforeEmission)),
        }
    }

    pub fn owned_in_session(&self, session: &Session) -> Result<Vec<OwnedPane>, Outcome> {
        self.memory
            .owned_in_session(session)
            .map_err(|refusal| store_refused(refusal, StorePhase::BeforeEmission))
    }

    fn finish_done(&mut self, owned: &OwnedPane, external: ExternalResult<()>) -> Completion {
        match external {
            ExternalResult::Succeeded(()) => Ok(self.record_attempt(
                owned,
                Attempt::Settled,
                Outcome::Done,
                StorePhase::ObservedEffect(ObservedEffect::Done),
            )),
            ExternalResult::Refused(refusal) => Ok(Outcome::Refusal(refusal)),
            ExternalResult::Unobserved(reason) => self.complete_unobserved(owned, reason),
            ExternalResult::Uncertain => Ok(self.retain_uncertain(owned)),
        }
    }

    fn complete_unobserved(&mut self, owned: &OwnedPane, reason: nexus::Unobserved) -> Completion {
        match reason {
            nexus::Unobserved::Unanswered => match self.retain_uncertain(owned) {
                Outcome::StoreRefusal(refusal) => Ok(Outcome::StoreRefusal(refusal)),
                _ => Err(reason),
            },
            reason => Err(reason),
        }
    }

    fn retain_uncertain(&mut self, owned: &OwnedPane) -> Outcome {
        self.record_attempt(
            owned,
            Attempt::Uncertain,
            Outcome::Uncertain,
            StorePhase::Uncertain,
        )
    }

    /// Records the pane's attempt and publishes the pane when it moved; the
    /// outcome when Memory records it, else the refusal in its phase.
    fn record_attempt(
        &mut self,
        owned: &OwnedPane,
        attempt: Attempt,
        outcome: Outcome,
        phase: StorePhase,
    ) -> Outcome {
        match self.memory.store_attempt(&owned.pane, attempt.clone()) {
            Answer::Succeeded => {
                let before = Known::from(owned);
                let after = Known {
                    attempt,
                    ..before.clone()
                };
                self.publish(Some(&before), after);
                outcome
            }
            Answer::MatrixRefusal(refusal) => store_refused(refusal, phase),
        }
    }
}

fn store_refused(matrix_refusal: MatrixRefusal, store_phase: StorePhase) -> Outcome {
    Outcome::StoreRefusal(StoreRefusal {
        matrix_refusal,
        store_phase,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use signal_capsule_nexus::{
        InstanceId, Message, Name, PaneId, Root, Sequence, Value, Variable, Workspace,
    };
    use std::cell::Cell;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Call {
        Owned,
        StoreOwned,
        CloseOwned,
        StoreAttempt,
        ReconcileListing,
        StorePending,
        FinishCreated,
        DiscardPending,
    }

    struct RefusingMemory {
        memory: InMemory,
        next: Cell<Option<Call>>,
    }

    impl RefusingMemory {
        fn new(memory: InMemory, next: Call) -> Self {
            Self {
                memory,
                next: Cell::new(Some(next)),
            }
        }

        fn refusal(&mut self, call: Call) -> Answer {
            if self.next.get() == Some(call) {
                self.next.set(None);
                Answer::MatrixRefusal(MatrixRefusal(Message("selected test refusal".into())))
            } else {
                Answer::Succeeded
            }
        }
    }

    impl Memory for RefusingMemory {
        fn owned(&self, pane: &Pane) -> Result<Option<OwnedPane>, MatrixRefusal> {
            if self.next.get() == Some(Call::Owned) {
                self.next.set(None);
                Err(MatrixRefusal(Message("selected test refusal".into())))
            } else {
                self.memory.owned(pane)
            }
        }

        fn owned_in_session(&self, session: &Session) -> Result<Vec<OwnedPane>, MatrixRefusal> {
            if self.next.get() == Some(Call::Owned) {
                self.next.set(None);
                Err(MatrixRefusal(Message("selected test refusal".into())))
            } else {
                self.memory.owned_in_session(session)
            }
        }

        fn project_listing(
            &self,
            session: &Session,
            observed: &[PaneObservation],
            protected: &Protected,
        ) -> Result<Vec<Known>, MatrixRefusal> {
            Ok(self.memory.project_listing(session, observed, protected))
        }

        fn store_owned(&mut self, pane: OwnedPane) -> Answer {
            match self.refusal(Call::StoreOwned) {
                Answer::Succeeded => self.memory.store_owned(pane),
                failed => failed,
            }
        }

        fn close_owned(&mut self, pane: &Pane) -> Answer {
            match self.refusal(Call::CloseOwned) {
                Answer::Succeeded => self.memory.close_owned(pane),
                failed => failed,
            }
        }

        fn store_attempt(&mut self, pane: &Pane, attempt: Attempt) -> Answer {
            match self.refusal(Call::StoreAttempt) {
                Answer::Succeeded => self.memory.store_attempt(pane, attempt),
                failed => failed,
            }
        }

        fn reconcile_listing(
            &mut self,
            session: &Session,
            observed: &[PaneObservation],
            protected: &Protected,
        ) -> Answer {
            if self.next.get() == Some(Call::ReconcileListing) {
                self.next.set(None);
                return Answer::MatrixRefusal(MatrixRefusal(Message(
                    "selected test refusal".into(),
                )));
            }
            self.memory.reconcile_listing(session, observed, protected)
        }

        fn pending(
            &self,
            creation_id: &CreationId,
        ) -> Result<Option<PendingCreation>, MatrixRefusal> {
            self.memory.pending(creation_id)
        }

        fn pending_in_session(
            &self,
            session: &Session,
        ) -> Result<Vec<PendingCreation>, MatrixRefusal> {
            self.memory.pending_in_session(session)
        }

        fn store_pending(&mut self, pending: PendingCreation) -> Answer {
            match self.refusal(Call::StorePending) {
                Answer::Succeeded => self.memory.store_pending(pending),
                failed => failed,
            }
        }

        fn finish_created(&mut self, creation_id: &CreationId, pane: Pane) -> Answer {
            match self.refusal(Call::FinishCreated) {
                Answer::Succeeded => self.memory.finish_created(creation_id, pane),
                failed => failed,
            }
        }

        fn discard_pending(&mut self, creation_id: &CreationId) -> Answer {
            match self.refusal(Call::DiscardPending) {
                Answer::Succeeded => self.memory.discard_pending(creation_id),
                failed => failed,
            }
        }
    }

    fn pane() -> Pane {
        Pane {
            session: Session("v1".into()),
            pane_id: PaneId("p1".into()),
        }
    }

    fn workspace() -> Workspace {
        Workspace {
            session: Session("v1".into()),
            root: Root("/tmp/v1".into()),
            variable_vector: vec![Variable {
                name: Name("FLOW_ID".into()),
                value: Value("af8fe3".into()),
            }],
        }
    }

    fn creation_id() -> CreationId {
        CreationId {
            instance_id: InstanceId("instance".into()),
            sequence: Sequence(1),
        }
    }

    fn pending() -> PendingCreation {
        PendingCreation {
            creation_id: creation_id(),
            principal: translator::Principal::UserId(translator::UserId(1000)),
            workspace: workspace(),
        }
    }

    /// The owner the pending creation's login makes.
    fn owner() -> Owner {
        Owner::UserId(signal_capsule_nexus::UserId(1000))
    }

    fn seeded() -> InMemory {
        let mut memory = InMemory::default();
        memory.store_owned(OwnedPane {
            owner: owner(),
            pane: pane(),
            workspace: workspace(),
            label_option: Some(Label("mind/versionOne".into())),
            state: State::Open,
            attempt: Attempt::Settled,
        });
        memory
    }

    #[test]
    fn creation_success_is_owned() {
        let mut core = Core::new(InMemory::default());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(creation_id(), ExternalResult::Succeeded(pane()))
                .unwrap(),
            Outcome::Pane(pane())
        );
        assert!(core.memory().owned(&pane()).expect("read").is_some());
    }

    #[test]
    fn a_created_pane_records_its_owner_and_is_no_one_elses() {
        let mut core = Core::new(InMemory::default());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(creation_id(), ExternalResult::Succeeded(pane())),
            Ok(Outcome::Pane(pane()))
        );
        let owned = core.memory().owned(&pane()).expect("read").expect("owned");
        assert_eq!(owned.owner, owner());
        assert_eq!(core.preflight(&pane(), &Reach::Owned(owner())), Ok(()));
        let peer = translator::Principal::PeerId(translator::PeerId("flow".into())).owner();
        assert_eq!(
            core.preflight(&pane(), &Reach::Owned(peer)),
            Err(Outcome::Unknown(pane()))
        );
    }

    /// The meta surface reaches every pane that has a record, whoever owns
    /// it, and no pane that has none.
    #[test]
    fn every_recorded_pane_is_within_the_reach_of_the_root() {
        let mut core = Core::new(InMemory::default());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(creation_id(), ExternalResult::Succeeded(pane())),
            Ok(Outcome::Pane(pane()))
        );
        assert_eq!(core.preflight(&pane(), &Reach::Every), Ok(()));
        let unrecorded = Pane {
            pane_id: PaneId("w:none".into()),
            ..pane()
        };
        assert_eq!(
            core.preflight(&unrecorded, &Reach::Every),
            Err(Outcome::Unknown(unrecorded.clone()))
        );
    }

    #[test]
    fn creation_store_refusal_precedes_any_external_attempt() {
        let mut core = Core::new(RefusingMemory::new(InMemory::default(), Call::StorePending));
        assert!(matches!(
            core.prepare_creation(pending()),
            Err(Outcome::StoreRefusal(StoreRefusal {
                store_phase: StorePhase::BeforeEmission,
                ..
            }))
        ));
    }

    #[test]
    fn uncertain_creation_keeps_one_pending_fact_without_a_pane() {
        let mut core = Core::new(InMemory::default());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(creation_id(), ExternalResult::Uncertain)
                .unwrap(),
            Outcome::Uncertain
        );
        assert!(core.memory().owned(&pane()).expect("owned read").is_none());
        assert_eq!(
            core.memory().pending(&creation_id()).expect("pending read"),
            Some(pending())
        );
    }

    #[test]
    fn unsubmitted_creation_discards_pending_and_returns_its_reason() {
        let mut core = Core::new(InMemory::default());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(
                creation_id(),
                ExternalResult::Unobserved(nexus::Unobserved::Unsubmitted),
            ),
            Err(nexus::Unobserved::Unsubmitted)
        );
        assert!(core
            .memory()
            .pending(&creation_id())
            .expect("pending read")
            .is_none());
    }

    #[test]
    fn an_unanswered_submission_preserves_pending_and_marks_a_pane_without_guessing_its_state() {
        use nexus::Unobserved::Unanswered;
        let mut core = Core::new(seeded());
        core.prepare_creation(pending()).expect("pending creation");
        assert_eq!(
            core.create(creation_id(), ExternalResult::Unobserved(Unanswered)),
            Err(Unanswered)
        );
        assert_eq!(
            core.memory().pending(&creation_id()).unwrap(),
            Some(pending())
        );
        let before = core.memory().owned(&pane()).unwrap().unwrap();
        assert_eq!(
            core.close(pane(), ExternalResult::Unobserved(Unanswered)),
            Err(Unanswered)
        );
        let after = core.memory().owned(&pane()).unwrap().unwrap();
        assert_eq!(after.state, before.state);
        assert_eq!(after.attempt, Attempt::Uncertain);
    }

    #[test]
    fn rejected_prompt_leaves_the_pane_unchanged() {
        let mut core = Core::new(seeded());
        let before = core.memory().owned(&pane()).expect("read").expect("owned");
        assert_eq!(
            core.prompt(
                pane(),
                Text("hello".into()),
                ExternalResult::Unobserved(nexus::Unobserved::Rejection(
                    nexus::Rejection::Unadmitted,
                )),
            ),
            Err(nexus::Unobserved::Rejection(nexus::Rejection::Unadmitted)),
        );
        assert_eq!(
            core.memory().owned(&pane()).expect("read").expect("owned"),
            before
        );
    }

    #[test]
    fn unanswered_listing_returns_reason_without_reconciling() {
        let mut core = Core::new(seeded());
        assert_eq!(
            core.list(
                pane().session,
                Protected::default(),
                ExternalResult::Unobserved(nexus::Unobserved::Unanswered),
            ),
            Err(nexus::Unobserved::Unanswered)
        );
        assert_eq!(
            core.memory()
                .owned(&pane())
                .expect("read")
                .expect("owned")
                .state,
            State::Open
        );
    }

    #[test]
    fn unknown_pane_stops_before_external_result_matters() {
        let mut core = Core::new(InMemory::default());
        assert_eq!(
            core.prompt(pane(), Text("hello".into()), ExternalResult::Succeeded(()))
                .unwrap(),
            Outcome::Unknown(pane())
        );
    }

    #[test]
    fn memory_refuses_to_claim_an_attempt_change_for_an_absent_pane() {
        let mut memory = InMemory::default();
        assert!(matches!(
            memory.store_attempt(&pane(), Attempt::Uncertain),
            Answer::MatrixRefusal(_)
        ));
    }

    #[test]
    fn external_refusal_is_preserved() {
        let refusal = Refusal {
            error_code: signal_capsule_nexus::ErrorCode("agent_not_ready".into()),
            exit_status_option: None,
            message: Message("agent is busy".into()),
        };
        let mut core = Core::new(seeded());
        assert_eq!(
            core.prompt(
                pane(),
                Text("hello".into()),
                ExternalResult::Refused(refusal.clone())
            )
            .unwrap(),
            Outcome::Refusal(refusal)
        );
    }

    #[test]
    fn uncertainty_is_bounded_by_the_owned_pane() {
        let mut core = Core::new(seeded());
        assert_eq!(
            core.prompt(pane(), Text("hello".into()), ExternalResult::Uncertain)
                .unwrap(),
            Outcome::Uncertain
        );
        assert_eq!(
            core.memory()
                .owned(&pane())
                .expect("read")
                .expect("owned")
                .attempt,
            Attempt::Uncertain
        );
    }

    #[test]
    fn repeated_uncertainty_remains_one_owned_pane_fact() {
        let mut core = Core::new(seeded());
        assert_eq!(
            core.prompt(pane(), Text("hello".into()), ExternalResult::Uncertain)
                .unwrap(),
            Outcome::Uncertain
        );
        assert_eq!(
            core.press(pane(), Keys(vec!["x".into()]), ExternalResult::Uncertain)
                .unwrap(),
            Outcome::Uncertain
        );
        let owned = core.memory().owned(&pane()).expect("read").expect("owned");
        assert_eq!(owned.attempt, Attempt::Uncertain);
    }

    #[test]
    fn observed_success_and_later_store_refusal_are_both_returned() {
        let mut memory = InMemory::default();
        memory.store_pending(pending());
        let mut core = Core::new(RefusingMemory::new(memory, Call::FinishCreated));
        let outcome = core
            .create(creation_id(), ExternalResult::Succeeded(pane()))
            .unwrap();
        assert!(matches!(
            outcome,
            Outcome::StoreRefusal(StoreRefusal {
                store_phase: StorePhase::ObservedEffect(ObservedEffect::Pane(_)),
                ..
            })
        ));
    }

    #[test]
    fn uncertainty_store_refusal_is_distinct() {
        let mut core = Core::new(RefusingMemory::new(seeded(), Call::StoreAttempt));
        let outcome = core
            .press(
                pane(),
                Keys(vec!["x".into()]),
                ExternalResult::Unobserved(nexus::Unobserved::Unanswered),
            )
            .unwrap();
        assert!(matches!(
            outcome,
            Outcome::StoreRefusal(StoreRefusal {
                store_phase: StorePhase::Uncertain,
                ..
            })
        ));
    }

    #[test]
    fn absence_becomes_dead_only_on_complete_successful_listing() {
        let mut core = Core::new(seeded());
        let outcome = core
            .list(
                Session("v1".into()),
                Protected::default(),
                ExternalResult::Succeeded(vec![]),
            )
            .unwrap();
        assert_eq!(
            outcome,
            Outcome::Listed(vec![Known {
                pane: pane(),
                label_option: Some(Label("mind/versionOne".into())),
                state: State::Dead,
                attempt: Attempt::Settled,
            }])
        );
    }

    fn observed(state: State) -> ExternalResult<Vec<PaneObservation>> {
        ExternalResult::Succeeded(vec![PaneObservation {
            pane: pane(),
            state,
        }])
    }

    fn known_of(state: State) -> Known {
        Known {
            pane: pane(),
            label_option: Some(Label("mind/versionOne".into())),
            state,
            attempt: Attempt::Settled,
        }
    }

    fn frame_of(state: State) -> signal::Frame<Panes, Known> {
        signal::Frame::Changed(known_of(state))
    }

    fn command() -> Command {
        use signal_capsule_nexus::{AgentKind, AgentName, Executable};
        Command {
            agent_name: AgentName("probe".into()),
            agent_kind: AgentKind::Codex,
            executable: Executable::Configured,
            string_vector: Vec::new(),
        }
    }

    fn panes_of(state: State) -> Panes {
        Panes(vec![Known {
            pane: pane(),
            label_option: Some(Label("mind/versionOne".into())),
            state,
            attempt: Attempt::Settled,
        }])
    }

    #[tokio::test]
    async fn a_subscription_opens_on_the_panes_that_are_not_dead() {
        use futures_util::StreamExt;
        let mut memory = seeded();
        let dead = Pane {
            session: pane().session,
            pane_id: PaneId("gone".into()),
        };
        memory.store_owned(OwnedPane {
            owner: owner(),
            pane: dead,
            workspace: workspace(),
            label_option: None,
            state: State::Dead,
            attempt: Attempt::Settled,
        });
        let mut core = Core::new(memory);
        let Subscription { mut stream, feed } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        assert!(feed.is_some(), "the first stream starts the feed");
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
    }

    #[tokio::test]
    async fn each_change_is_published_once_after_memory_succeeds() {
        use futures_util::StreamExt;
        let mut core = Core::new(seeded());
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Busy))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Busy))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Idle))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(
            core.close(pane(), ExternalResult::Succeeded(())).unwrap(),
            Outcome::Done
        );
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(stream.next().await, Some(frame_of(State::Busy)));
        assert_eq!(stream.next().await, Some(frame_of(State::Idle)));
        assert_eq!(stream.next().await, Some(frame_of(State::Dead)));
        let late = core
            .subscribe(&pane().session, Capacity(8))
            .expect("a second stream opens on the Publisher");
        assert!(
            late.feed.is_none(),
            "one Publisher and one feed per session"
        );
        let mut late = late.stream;
        assert_eq!(
            late.next().await,
            Some(signal::Frame::Opened(Panes(Vec::new())))
        );
    }

    #[tokio::test]
    async fn the_list_answer_and_the_published_change_are_the_one_reconciled_known() {
        use futures_util::StreamExt;
        let mut memory = seeded();
        assert_eq!(
            memory.store_attempt(&pane(), Attempt::Uncertain),
            Answer::Succeeded
        );
        let mut core = Core::new(memory);
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        let outcome = core
            .list(pane().session, Protected::default(), observed(State::Open))
            .unwrap();
        assert_eq!(outcome, Outcome::Listed(vec![known_of(State::Open)]));
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(Panes(vec![Known {
                attempt: Attempt::Uncertain,
                ..known_of(State::Open)
            }])))
        );
        assert_eq!(stream.next().await, Some(frame_of(State::Open)));
        let stored = core
            .memory()
            .owned(&pane())
            .expect("memory answers")
            .expect("owned");
        assert_eq!(Known::from(&stored), known_of(State::Open));
    }

    #[tokio::test]
    async fn a_lagged_subscriber_is_given_the_state_and_goes_on() {
        use futures_util::StreamExt;
        let mut core = Core::new(seeded());
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(1))
            .expect("Memory gives the panes");
        for state in [State::Busy, State::Idle, State::Busy] {
            assert!(matches!(
                core.list(pane().session, Protected::default(), observed(state))
                    .unwrap(),
                Outcome::Listed(_)
            ));
        }
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Lagged(panes_of(State::Busy)))
        );
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Idle))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(stream.next().await, Some(frame_of(State::Idle)));
    }

    #[tokio::test]
    async fn a_refused_memory_change_publishes_nothing() {
        use futures_util::StreamExt;
        let mut core = Core::new(RefusingMemory::new(seeded(), Call::CloseOwned));
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        assert!(matches!(
            core.close(pane(), ExternalResult::Succeeded(())).unwrap(),
            Outcome::StoreRefusal(_)
        ));
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Idle))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(stream.next().await, Some(frame_of(State::Idle)));
    }

    #[tokio::test]
    async fn a_start_publishes_the_pane_whole_with_its_label() {
        use futures_util::StreamExt;
        let mut core = Core::new(seeded());
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        let started = core.start(
            pane(),
            command(),
            Label("mind/designer".into()),
            ExternalResult::Succeeded(State::Open),
        );
        assert_eq!(started.unwrap(), Outcome::Done);
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Changed(Known {
                label_option: Some(Label("mind/designer".into())),
                ..known_of(State::Open)
            }))
        );
    }

    #[tokio::test]
    async fn an_attempt_that_moved_is_published_and_settled_by_the_listing() {
        use futures_util::StreamExt;
        let mut core = Core::new(seeded());
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        assert_eq!(
            core.prompt(
                pane(),
                Text("hello".into()),
                ExternalResult::Unobserved(nexus::Unobserved::Unanswered)
            ),
            Err(nexus::Unobserved::Unanswered)
        );
        assert_eq!(
            core.prompt(
                pane(),
                Text("hello".into()),
                ExternalResult::Unobserved(nexus::Unobserved::Unanswered)
            ),
            Err(nexus::Unobserved::Unanswered)
        );
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Open))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Changed(Known {
                attempt: Attempt::Uncertain,
                ..known_of(State::Open)
            }))
        );
        assert_eq!(stream.next().await, Some(frame_of(State::Open)));
    }

    #[tokio::test]
    async fn a_resize_moves_every_open_stream_of_every_session() {
        use futures_util::StreamExt;
        let mut core = Core::new(seeded());
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("Memory gives the panes");
        let _second = core
            .subscribe(&pane().session, Capacity(8))
            .expect("a second stream opens on the Publisher");
        let other = Session("other".into());
        let _third = core
            .subscribe(&other, Capacity(8))
            .expect("an empty session subscribes");
        for state in [State::Busy, State::Idle] {
            assert!(matches!(
                core.list(pane().session, Protected::default(), observed(state))
                    .unwrap(),
                Outcome::Listed(_)
            ));
        }
        assert_eq!(core.resize(Capacity(1)), Reached(3));
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Opened(panes_of(State::Open)))
        );
        assert_eq!(
            stream.next().await,
            Some(signal::Frame::Lagged(panes_of(State::Idle)))
        );
        assert!(matches!(
            core.list(pane().session, Protected::default(), observed(State::Busy))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(stream.next().await, Some(frame_of(State::Busy)));
    }

    #[test]
    fn the_last_stream_takes_the_publisher_and_ends_the_feed() {
        let mut core = Core::new(seeded());
        let first = core.subscribe(&pane().session, Capacity(8)).expect("first");
        let second = core
            .subscribe(&pane().session, Capacity(8))
            .expect("second");
        let mut feed = first.feed.expect("the first stream starts the feed");
        assert!(second.feed.is_none());
        assert_eq!(core.publication_count(), 1);
        core.unsubscribe(&pane().session);
        assert_eq!(core.publication_count(), 1);
        assert_eq!(
            feed.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        core.unsubscribe(&pane().session);
        assert_eq!(core.publication_count(), 0);
        assert_eq!(feed.try_recv(), Ok(()), "the last stream ends the feed");
    }

    #[tokio::test]
    async fn a_protected_pane_passes_through_a_listing_whole_and_publishes_nothing() {
        use futures_util::StreamExt;
        let mut memory = seeded();
        let uncertain = Pane {
            session: pane().session,
            pane_id: PaneId("prompted".into()),
        };
        memory.store_owned(OwnedPane {
            owner: owner(),
            pane: uncertain.clone(),
            workspace: workspace(),
            label_option: None,
            state: State::Busy,
            attempt: Attempt::Uncertain,
        });
        let mut core = Core::new(memory);
        let Subscription { mut stream, .. } = core
            .subscribe(&pane().session, Capacity(8))
            .expect("subscribes");
        assert!(matches!(
            stream.next().await,
            Some(signal::Frame::Opened(_))
        ));
        let protected = Protected(HashSet::from([uncertain.clone()]));
        // The protected pane is absent from the listing, and is not counted dead.
        let outcome = core
            .list(pane().session, protected.clone(), observed(State::Busy))
            .unwrap();
        let Outcome::Listed(known) = outcome else {
            panic!("listed")
        };
        let kept = known
            .iter()
            .find(|known| known.pane == uncertain)
            .expect("listed");
        assert_eq!(
            (kept.state.clone(), kept.attempt.clone()),
            (State::Busy, Attempt::Uncertain)
        );
        let stored = core.memory().owned(&uncertain).unwrap().expect("owned");
        assert_eq!(
            (stored.state, stored.attempt),
            (State::Busy, Attempt::Uncertain)
        );
        // Only the reconciled pane moved; the protected one published nothing.
        assert_eq!(stream.next().await, Some(frame_of(State::Busy)));
        assert!(matches!(
            core.list(pane().session, protected, observed(State::Idle))
                .unwrap(),
            Outcome::Listed(_)
        ));
        assert_eq!(stream.next().await, Some(frame_of(State::Idle)));
    }
}
