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

use matrix::Configuration;
use signal::{Herdr, Latest, Model, ModelId, QuintupleEffort, SextupleEffort};

/// Every Model, once each, at some effort: the one list the completeness of a
/// configuration is checked against. The Nexus holds no datom, so it cannot
/// enumerate a variant's own; the effort here only names which variant.
pub const EVERY_MODEL: [Model; 8] = [
    Model::Fable(QuintupleEffort::Low),
    Model::Opus(QuintupleEffort::Low),
    Model::Sonnet(QuintupleEffort::Low),
    Model::Haiku(QuintupleEffort::Low),
    Model::Astra(SextupleEffort::Low),
    Model::Sol(SextupleEffort::Low),
    Model::Luna(QuintupleEffort::Low),
    Model::Terra(SextupleEffort::Low),
];

impl Model {
    /// Whether the Latest is the one of this model, at any effort: the one
    /// place a Model is paired with its Latest.
    pub fn is_latest(&self, latest: &Latest) -> bool {
        matches!(
            (self, latest),
            (Model::Fable(_), Latest::Fable(_))
                | (Model::Opus(_), Latest::Opus(_))
                | (Model::Sonnet(_), Latest::Sonnet(_))
                | (Model::Haiku(_), Latest::Haiku(_))
                | (Model::Astra(_), Latest::Astra(_))
                | (Model::Sol(_), Latest::Sol(_))
                | (Model::Luna(_), Latest::Luna(_))
                | (Model::Terra(_), Latest::Terra(_))
        )
    }
}

impl Latest {
    /// The id this Latest names.
    pub fn model_id(&self) -> &ModelId {
        match self {
            Latest::Fable(id)
            | Latest::Opus(id)
            | Latest::Sonnet(id)
            | Latest::Haiku(id)
            | Latest::Astra(id)
            | Latest::Sol(id)
            | Latest::Luna(id)
            | Latest::Terra(id) => id,
        }
    }
}

/// Whether two Latest are of the same model.
fn same_model(first: &Latest, second: &Latest) -> bool {
    EVERY_MODEL
        .iter()
        .any(|model| model.is_latest(first) && model.is_latest(second))
}

/// A configuration the Nexus can start from: its herdr, and one Latest for
/// every Model, so a Start always finds the id of its Model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompleteConfiguration {
    herdr: Herdr,
    latest_vector: Vec<Latest>,
}

impl CompleteConfiguration {
    /// The configuration whole, the last Latest of a Model holding and the
    /// order kept; the Models it names no Latest for, when there are any.
    pub fn of(configuration: &Configuration) -> Result<Self, Vec<Model>> {
        let held = |model: &Model| {
            configuration
                .latest_vector
                .iter()
                .rev()
                .find(|latest| model.is_latest(latest))
        };
        let missing: Vec<Model> = EVERY_MODEL
            .iter()
            .filter(|model| held(model).is_none())
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(missing);
        }
        // The order it was written in stays; the last Latest of a Model
        // holds.
        let latest_vector = configuration
            .latest_vector
            .iter()
            .enumerate()
            .filter(|(index, latest)| {
                !configuration.latest_vector[index + 1..]
                    .iter()
                    .any(|later| same_model(latest, later))
            })
            .map(|(_, latest)| latest.clone())
            .collect();
        Ok(Self {
            herdr: configuration.herdr.clone(),
            latest_vector,
        })
    }

    pub fn herdr(&self) -> &Herdr {
        &self.herdr
    }

    /// The id a Model is started with: its Latest's.
    pub fn model_id(&self, model: &Model) -> &ModelId {
        self.latest_vector
            .iter()
            .find(|latest| model.is_latest(latest))
            .map(Latest::model_id)
            .expect("a complete configuration holds a Latest for every Model")
    }

    /// This configuration with its herdr replaced.
    pub fn with_herdr(&self, herdr: Herdr) -> Self {
        Self {
            herdr,
            latest_vector: self.latest_vector.clone(),
        }
    }

    /// This configuration with the Latest of its model replaced: the others
    /// are retained and the new one is pushed.
    pub fn with_latest(&self, latest: Latest) -> Self {
        let mut latest_vector: Vec<Latest> = self
            .latest_vector
            .iter()
            .filter(|held| !same_model(held, &latest))
            .cloned()
            .collect();
        latest_vector.push(latest);
        Self {
            herdr: self.herdr.clone(),
            latest_vector,
        }
    }

    /// The configuration as the Matrix declares it.
    pub fn configuration(&self) -> Configuration {
        Configuration {
            herdr: self.herdr.clone(),
            latest_vector: self.latest_vector.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};

    /// The public contract covers the stand-in message and Loom contracts, the
    /// harness library and the Nexus's, and the meta contract covers the public
    /// one, so a change in any of them changes the greeting.
    #[test]
    fn the_contracts_cover_what_they_import() {
        assert_eq!(
            signal::DIGEST,
            Handshake::composed(
                ContractDigest(5_043_139_078_374_176_710),
                &[
                    nexus::DIGEST,
                    message::signal::DIGEST,
                    harness::DIGEST,
                    loom::DIGEST,
                ],
            ),
        );
        assert_eq!(
            meta::DIGEST,
            Handshake::composed(
                ContractDigest(-5_931_411_499_486_824_252),
                &[signal::DIGEST]
            ),
        );
    }

    /// The signal comes in nothing wrapped, so each socket greets with the
    /// digest of the signal itself. These two values identify the 1.1.1 wire
    /// to outside clients.
    #[test]
    fn both_sockets_greet_with_the_signal_itself() {
        assert_eq!(signal::Input::greeting().contract_digest, signal::DIGEST);
        assert_eq!(meta::Input::greeting().contract_digest, meta::DIGEST);
        let public = Handshake {
            contract_digest: ContractDigest(PUBLIC_GREETING),
        };
        let meta = Handshake {
            contract_digest: ContractDigest(META_GREETING),
        };
        assert_eq!(
            signal::Input::receipt(&public),
            HandshakeReceipt::Greeted(public.contract_digest)
        );
        assert_eq!(
            meta::Input::receipt(&meta),
            HandshakeReceipt::Greeted(meta.contract_digest)
        );
    }

    /// Peers on 0.12.8, on 1.0.0, on 1.0.1 and 1.0.2, and on 1.1.0 greeted
    /// with their own digests, the last four over the Call envelope. The
    /// receiver returns its own digest to each of them.
    #[test]
    fn both_sockets_refuse_the_predecessors_with_the_current_digest() {
        for (old_public, old_meta) in [
            (3_954_104_776_897_008_619, -4_411_439_462_134_814_759),
            (3_670_452_718_644_902_924, 3_604_744_331_957_054_185),
            (-51_456_225_404_318_977, 2_503_255_465_091_722_664),
            (-4_786_689_020_765_508_702, -5_702_562_799_808_329_670),
        ] {
            let old_public = Handshake {
                contract_digest: ContractDigest(old_public),
            };
            let old_meta = Handshake {
                contract_digest: ContractDigest(old_meta),
            };
            assert_eq!(
                signal::Input::receipt(&old_public),
                HandshakeReceipt::ContractMismatch(signal::DIGEST)
            );
            assert_eq!(
                meta::Input::receipt(&old_meta),
                HandshakeReceipt::ContractMismatch(meta::DIGEST)
            );
        }
    }

    #[test]
    fn neither_socket_accepts_the_others_greeting() {
        assert_eq!(
            signal::Input::receipt(&meta::Input::greeting()),
            HandshakeReceipt::ContractMismatch(signal::DIGEST)
        );
        assert_eq!(
            meta::Input::receipt(&signal::Input::greeting()),
            HandshakeReceipt::ContractMismatch(meta::DIGEST)
        );
    }

    const PUBLIC_GREETING: i64 = 4_665_067_373_384_797_199;
    const META_GREETING: i64 = -5_079_629_120_090_245_485;
}
