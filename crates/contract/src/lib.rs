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

use matrix::Configuration;
use signal::{Latest, Model, ModelId};

/// Every Model, once each: the order a configuration's Latest is written in.
pub const EVERY_MODEL: [Model; 8] = [
    Model::Fable,
    Model::Opus,
    Model::Sonnet,
    Model::Haiku,
    Model::Astra,
    Model::Sol,
    Model::Luna,
    Model::Terra,
];

/// The id each Model is started with now: one for every Model, whole, so a
/// Start always finds the id of its Model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelIds {
    fable: ModelId,
    opus: ModelId,
    sonnet: ModelId,
    haiku: ModelId,
    astra: ModelId,
    sol: ModelId,
    luna: ModelId,
    terra: ModelId,
}

impl ModelIds {
    /// The ids a configuration's Latest names, the last of a Model holding;
    /// the Models it names no id for, when there are any.
    pub fn of(configuration: &Configuration) -> Result<Self, Vec<Model>> {
        let id = |model: &Model| {
            configuration
                .latest_vector
                .iter()
                .rev()
                .find(|latest| &latest.model == model)
                .map(|latest| latest.model_id.clone())
        };
        let missing: Vec<Model> = EVERY_MODEL
            .iter()
            .filter(|model| id(model).is_none())
            .cloned()
            .collect();
        match (
            id(&Model::Fable),
            id(&Model::Opus),
            id(&Model::Sonnet),
            id(&Model::Haiku),
            id(&Model::Astra),
            id(&Model::Sol),
            id(&Model::Luna),
            id(&Model::Terra),
        ) {
            (
                Some(fable),
                Some(opus),
                Some(sonnet),
                Some(haiku),
                Some(astra),
                Some(sol),
                Some(luna),
                Some(terra),
            ) => Ok(Self {
                fable,
                opus,
                sonnet,
                haiku,
                astra,
                sol,
                luna,
                terra,
            }),
            _ => Err(missing),
        }
    }

    /// The id a Model is started with.
    pub fn model_id(&self, model: &Model) -> &ModelId {
        match model {
            Model::Fable => &self.fable,
            Model::Opus => &self.opus,
            Model::Sonnet => &self.sonnet,
            Model::Haiku => &self.haiku,
            Model::Astra => &self.astra,
            Model::Sol => &self.sol,
            Model::Luna => &self.luna,
            Model::Terra => &self.terra,
        }
    }

    /// A Latest replaces the id of its Model.
    pub fn set(&mut self, latest: &Latest) {
        let held = match latest.model {
            Model::Fable => &mut self.fable,
            Model::Opus => &mut self.opus,
            Model::Sonnet => &mut self.sonnet,
            Model::Haiku => &mut self.haiku,
            Model::Astra => &mut self.astra,
            Model::Sol => &mut self.sol,
            Model::Luna => &mut self.luna,
            Model::Terra => &mut self.terra,
        };
        *held = latest.model_id.clone();
    }

    /// One Latest for each Model, in the order of [`EVERY_MODEL`].
    pub fn latest_vector(&self) -> Vec<Latest> {
        EVERY_MODEL
            .iter()
            .map(|model| Latest {
                model: model.clone(),
                model_id: self.model_id(model).clone(),
            })
            .collect()
    }
}

/// A configuration the Nexus can start from: its herdr, and an id for every
/// Model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompleteConfiguration {
    pub herdr: signal::Herdr,
    pub model_ids: ModelIds,
}

impl CompleteConfiguration {
    /// The configuration whole; the Models it names no id for, when there
    /// are any.
    pub fn of(configuration: &Configuration) -> Result<Self, Vec<Model>> {
        Ok(Self {
            herdr: configuration.herdr.clone(),
            model_ids: ModelIds::of(configuration)?,
        })
    }

    /// The configuration as the Matrix declares it, one Latest for each
    /// Model.
    pub fn configuration(&self) -> Configuration {
        Configuration {
            herdr: self.herdr.clone(),
            latest_vector: self.model_ids.latest_vector(),
        }
    }
}
