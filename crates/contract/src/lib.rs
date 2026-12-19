//! The Capsule Nexus's contracts, each generated whole from its Ethos: the
//! public `signal`, the `meta` signal, the `matrix` the Nexus holds and the
//! `emission` it sends its translator. The Nexus works on these types and
//! makes no string; every herdr word is the translator's, under `herdr`.

#[path = "generated/signal.rs"]
pub mod signal;

#[path = "generated/meta.rs"]
pub mod meta;

#[path = "generated/matrix.rs"]
pub mod matrix;

#[path = "generated/emission.rs"]
pub mod emission;

pub mod effort;

#[cfg(feature = "herdr")]
pub mod herdr;

#[cfg(feature = "herdr")]
mod translating;

use harness::Launch;
use matrix::Configuration;
use signal::{Harness, Herdr, Latest, Latests, Model, ModelId};

impl Harness {
    /// Whether the harness takes this launch: Codex takes no id to begin a
    /// session, as it makes its own. This is the one place that says so; the
    /// Nexus refuses such a Start `Unlaunchable` before any emission.
    pub fn takes(&self, launch: &Launch) -> bool {
        !matches!((self, launch), (Harness::Codex, Launch::Begin(_)))
    }
}

impl Latests {
    /// The id a Model is started with: the Latest of its variant, its effort
    /// not read, or none when no Latest is held for it.
    pub fn model_id_of_model_variant(&self, model: &Model) -> Option<&ModelId> {
        self.0
            .iter()
            .find(|latest| std::mem::discriminant(&latest.model) == std::mem::discriminant(model))
            .map(|latest| &latest.model_id)
    }

    /// These Latests with the Latest of the new one's model variant replaced:
    /// the others are retained and the new one is pushed, so one Latest is
    /// held for a variant.
    pub fn with_latest_replacing_model_variant(&self, latest: Latest) -> Self {
        let mut held: Vec<Latest> = self
            .0
            .iter()
            .filter(|held| {
                std::mem::discriminant(&held.model) != std::mem::discriminant(&latest.model)
            })
            .cloned()
            .collect();
        held.push(latest);
        Self(held)
    }
}

impl Configuration {
    /// This configuration with its herdr replaced.
    pub fn with_herdr(&self, herdr: Herdr) -> Self {
        Self {
            herdr,
            latests: self.latests.clone(),
        }
    }
}
