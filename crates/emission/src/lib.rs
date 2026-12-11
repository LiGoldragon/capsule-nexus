#[path = "generated/emission.rs"]
mod generated;
pub use generated::*;

/// An emission whose lane failed is answered by its own variant, apart from
/// every outcome the translator observed in the world.
impl nexus_exchange::LaneFailing for Outcome {
    fn lane_failed(lane_failure: nexus_exchange::LaneFailure) -> Self {
        Self::LaneFailed(lane_failure)
    }
}

/// The root emission ends in the root outcome.
impl Emitted for Emission {
    type Outcome = Outcome;
}

/// The root emission emits as the emission it holds does, its outcome under
/// the root outcome's variant of that name. This is written by hand until
/// the generator emits it with the root.
impl<Translator> Emittable<Translator> for Emission
where
    Herdr: Emittable<Translator>,
{
    fn emit(&self, translator: &Translator) -> Outcome {
        match self {
            Self::Herdr(herdr) => Outcome::ExternalOutcome(herdr.emit(translator)),
        }
    }
}

const MANAGED_WORKSPACE_PREFIX: &str = "capsule-nexus-v0:";

/// Encodes the creation correlation into the one external workspace label.
pub fn managed_workspace_label(id: &signal_capsule_nexus::CreationId) -> WorkspaceLabel {
    WorkspaceLabel(format!(
        "{MANAGED_WORKSPACE_PREFIX}{}:{}:{}",
        id.instance_id.0.len(),
        id.instance_id.0,
        id.sequence.0,
    ))
}

/// Recognizes only the canonical label emitted by [`managed_workspace_label`].
pub fn managed_creation_id(label: &WorkspaceLabel) -> Option<signal_capsule_nexus::CreationId> {
    let rest = label.0.strip_prefix(MANAGED_WORKSPACE_PREFIX)?;
    let (length_text, rest) = rest.split_once(':')?;
    let length: usize = length_text.parse().ok()?;
    let instance = rest.get(..length)?;
    let sequence = rest.get(length..)?.strip_prefix(':')?;
    let sequence: i64 = sequence.parse().ok()?;
    if length.to_string() != length_text
        || sequence <= 0
        || sequence.to_string() != rest.get(length + 1..)?
    {
        return None;
    }
    Some(signal_capsule_nexus::CreationId {
        instance_id: signal_capsule_nexus::InstanceId(instance.to_owned()),
        sequence: signal_capsule_nexus::Sequence(sequence),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_workspace_marker_round_trips_delimiter_bearing_instance() {
        let creation = signal_capsule_nexus::CreationId {
            instance_id: signal_capsule_nexus::InstanceId("a:b:λ".into()),
            sequence: signal_capsule_nexus::Sequence(42),
        };
        let label = managed_workspace_label(&creation);
        assert_eq!(managed_creation_id(&label), Some(creation));
    }

    #[test]
    fn managed_workspace_marker_requires_canonical_full_consumption() {
        for label in [
            "capsule-nexus-v0:01:a:1",
            "capsule-nexus-v0:1:a:01",
            "capsule-nexus-v0:2:a:1",
            "capsule-nexus-v0:1:a:1:tail",
            "ordinary-label",
        ] {
            assert_eq!(managed_creation_id(&WorkspaceLabel(label.into())), None);
        }
    }
}
