//! Read the expected Herdr answer without confusing a lane failure with one.

use crate::EmissionResult;
use capsule_nexus_core::ExternalResult;
use emission_capsule_nexus::{
    AgentListing, ExternalOutcome, PaneListing, PaneObservation, WorkspaceListing,
};
use signal_capsule_nexus::{Pane, State};

type Listing<T> = Result<Vec<T>, ExternalResult<Vec<PaneObservation>>>;

pub(super) trait ReadingHerdr: Sized {
    fn read<T, U>(
        self,
        take: impl FnOnce(ExternalOutcome) -> Option<T>,
    ) -> Result<T, ExternalResult<U>>;

    fn effect<T>(self, take: impl FnOnce(ExternalOutcome) -> Option<T>) -> ExternalResult<T> {
        self.read(take)
            .map_or_else(std::convert::identity, ExternalResult::Succeeded)
    }

    fn created(self) -> ExternalResult<Pane> {
        self.effect(|reply| match reply {
            ExternalOutcome::Created(pane) => Some(pane),
            _ => None,
        })
    }

    fn started(self) -> ExternalResult<State> {
        self.effect(|reply| match reply {
            ExternalOutcome::Started(state) => Some(state),
            _ => None,
        })
    }

    fn done(self) -> ExternalResult<()> {
        self.effect(|reply| (reply == ExternalOutcome::Done).then_some(()))
    }

    fn closed(self) -> ExternalResult<()>;

    fn panes(self) -> Listing<PaneListing> {
        self.read(|reply| match reply {
            ExternalOutcome::Panes(panes) => Some(panes),
            _ => None,
        })
    }

    fn agents(self) -> Listing<AgentListing> {
        self.read(|reply| match reply {
            ExternalOutcome::Agents(agents) => Some(agents),
            _ => None,
        })
    }

    fn workspaces(self) -> Listing<WorkspaceListing> {
        self.read(|reply| match reply {
            ExternalOutcome::Workspaces(workspaces) => Some(workspaces),
            _ => None,
        })
    }
}

impl ReadingHerdr for EmissionResult {
    fn read<T, U>(
        self,
        take: impl FnOnce(ExternalOutcome) -> Option<T>,
    ) -> Result<T, ExternalResult<U>> {
        match self {
            Err(reason) => Err(ExternalResult::Unobserved(reason)),
            Ok(ExternalOutcome::Refused(refusal)) => Err(ExternalResult::Refused(refusal)),
            Ok(reply) => take(reply).ok_or(ExternalResult::Uncertain),
        }
    }

    fn closed(self) -> ExternalResult<()> {
        match self {
            Ok(ExternalOutcome::Refused(refusal)) if refusal.error_code.0 == "pane_not_found" => {
                ExternalResult::Succeeded(())
            }
            other => other.done(),
        }
    }
}
