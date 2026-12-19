//! The words the harnesses call an effort by, written here and nowhere else:
//! the translator's herdr command lines and agent names, and the Codex
//! Harness Nexus's configuration, all call these. Plain data, no feature.

use crate::signal::{Model, QuintupleEffort, SextupleEffort};

/// The configuration key Codex reads a thread's effort from, in its `-c`
/// command-line setting and in a thread's configuration alike.
pub const CODEX_EFFORT_CONFIGURATION_KEY: &str = "model_reasoning_effort";

/// Every effort there is, the sextuple's: the quintuple's are among them.
const EVERY_EFFORT: [SextupleEffort; 6] = [
    SextupleEffort::Low,
    SextupleEffort::Medium,
    SextupleEffort::High,
    SextupleEffort::ExtraHigh,
    SextupleEffort::Max,
    SextupleEffort::Ultra,
];

impl From<&QuintupleEffort> for SextupleEffort {
    fn from(effort: &QuintupleEffort) -> Self {
        match effort {
            QuintupleEffort::Low => SextupleEffort::Low,
            QuintupleEffort::Medium => SextupleEffort::Medium,
            QuintupleEffort::High => SextupleEffort::High,
            QuintupleEffort::ExtraHigh => SextupleEffort::ExtraHigh,
            QuintupleEffort::Max => SextupleEffort::Max,
        }
    }
}

impl SextupleEffort {
    /// The word the harnesses call the effort by, on their command lines, in
    /// their configuration and in an agent's name. [`SextupleEffort::of_word`]
    /// reads one back through this.
    pub fn word(&self) -> &'static str {
        match self {
            SextupleEffort::Low => "low",
            SextupleEffort::Medium => "medium",
            SextupleEffort::High => "high",
            SextupleEffort::ExtraHigh => "xhigh",
            SextupleEffort::Max => "max",
            SextupleEffort::Ultra => "ultra",
        }
    }

    /// The effort a word names, or none for a word no effort has.
    pub fn of_word(word: &str) -> Option<Self> {
        EVERY_EFFORT
            .iter()
            .find(|effort| effort.word() == word)
            .cloned()
    }
}

impl QuintupleEffort {
    /// The word the harnesses call the effort by: the sextuple's word for the
    /// same effort.
    pub fn word(&self) -> &'static str {
        SextupleEffort::from(self).word()
    }
}

impl Model {
    /// The effort the model carries, as the sextuple's.
    pub fn effort(&self) -> SextupleEffort {
        match self {
            Model::Fable(effort)
            | Model::Opus(effort)
            | Model::Sonnet(effort)
            | Model::Haiku(effort)
            | Model::Luna(effort) => effort.into(),
            Model::Astra(effort) | Model::Sol(effort) | Model::Terra(effort) => effort.clone(),
        }
    }

    /// The word the effort the model carries is called by.
    pub fn effort_word(&self) -> &'static str {
        self.effort().word()
    }
}
