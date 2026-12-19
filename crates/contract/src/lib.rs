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

#[cfg(feature = "herdr")]
pub mod herdr;

#[cfg(feature = "herdr")]
mod translating;

use harness::Launch;
use matrix::Configuration;
use signal::{Harness, Herdr, Latest, Model, ModelId};

impl Harness {
    /// Whether the harness takes this launch: Codex takes no id to begin a
    /// session, as it makes its own. This is the one place that says so; the
    /// Nexus refuses such a Start `Unlaunchable` before any emission.
    pub fn takes(&self, launch: &Launch) -> bool {
        !matches!((self, launch), (Harness::Codex, Launch::Begin(_)))
    }
}

impl Configuration {
    /// The id a Model is started with: the Latest of its variant, its effort
    /// not read, or none when the configuration holds no Latest for it.
    pub fn model_id(&self, model: &Model) -> Option<&ModelId> {
        self.latest_vector
            .iter()
            .find(|latest| std::mem::discriminant(&latest.model) == std::mem::discriminant(model))
            .map(|latest| &latest.model_id)
    }

    /// This configuration with its herdr replaced.
    pub fn with_herdr(&self, herdr: Herdr) -> Self {
        Self {
            herdr,
            latest_vector: self.latest_vector.clone(),
        }
    }

    /// This configuration with the Latest of its model's variant replaced:
    /// the others are retained and the new one is pushed.
    pub fn with_latest(&self, latest: Latest) -> Self {
        let mut latest_vector: Vec<Latest> = self
            .latest_vector
            .iter()
            .filter(|held| {
                std::mem::discriminant(&held.model) != std::mem::discriminant(&latest.model)
            })
            .cloned()
            .collect();
        latest_vector.push(latest);
        Self {
            herdr: self.herdr.clone(),
            latest_vector,
        }
    }
}
