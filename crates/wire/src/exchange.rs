//! Both Capsule Nexus sockets speak `signal`'s exchange layer, which
//! `nexus-exchange` frames and `nexus-serving` serves.
//!
//! The query of every exchange is the Call with its Caller:
//! `public_call::Input` on the public socket, `meta_call::Input` on the meta
//! socket. Each greets with the digest of its call file and of the payload
//! contract it carries, so a change of either is a different greeting.

use crate::{meta_call, meta_payload, public_call, public_payload};
use shared_translator::Caller;
use signal::Contracted;
use translator_contract::{Answered, Enveloping, NexusFailure};

/// The authored source of the public call file.
pub const PUBLIC_CALL_ETHOS: &str = include_str!("../ethos/public-call.ethos");

/// The authored source of the meta call file.
pub const META_CALL_ETHOS: &str = include_str!("../ethos/meta-call.ethos");

/// A call file followed by the source of the payload contract it carries, as
/// one text.
const fn joined<const LENGTH: usize>(call: &str, payload: &str) -> [u8; LENGTH] {
    let (call, payload) = (call.as_bytes(), payload.as_bytes());
    assert!(call.len() + payload.len() == LENGTH);
    let mut text = [0; LENGTH];
    let mut index = 0;
    while index < call.len() {
        text[index] = call[index];
        index += 1;
    }
    while index < LENGTH {
        text[index] = payload[index - call.len()];
        index += 1;
    }
    text
}

/// The source of a call's contract: its call file, then the source of the
/// contract of the payload it carries.
macro_rules! carrying {
    ($call:expr, $payload:ty) => {{
        const CALL: &str = $call;
        const PAYLOAD: &str = <$payload as Contracted>::CONTRACT_SOURCE;
        const TEXT: [u8; CALL.len() + PAYLOAD.len()] = joined(CALL, PAYLOAD);
        match core::str::from_utf8(&TEXT) {
            Ok(source) => source,
            Err(_) => panic!("two sources joined are text"),
        }
    }};
}

/// The public socket greets with the digest of the public call file and the
/// ordinary contract it carries.
impl Contracted for crate::public_call::Input {
    const CONTRACT_SOURCE: &'static str = carrying!(PUBLIC_CALL_ETHOS, signal_capsule_nexus::Input);
}

/// The meta socket greets with the digest of the meta call file and the
/// core-meta contract it carries.
impl Contracted for crate::meta_call::Input {
    const CONTRACT_SOURCE: &'static str =
        carrying!(META_CALL_ETHOS, core_meta_capsule_nexus::Input);
}

impl Enveloping for public_call::Input {
    type Caller = Caller;
    type Input = signal_capsule_nexus::Input;
    type Response = public_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        public_call::Input::Call(public_call::Call_Data {
            caller,
            public_input: public_payload::Input(input),
        })
    }
}

impl Answered for public_call::Output {
    type Output = signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        match response {
            public_call::Output::Answered(output) => Ok(output.0),
            public_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

/// Every meta input is carried as its twin of the daemon's core-meta
/// contract, whole.
impl Enveloping for meta_call::Input {
    type Caller = Caller;
    type Input = meta_signal_capsule_nexus::Input;
    type Response = meta_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        use core_meta_capsule_nexus as core_meta;
        use meta_signal_capsule_nexus::Input;
        let meta_input = match input {
            Input::Configure(setting) => core_meta::Input::Configure(setting),
            Input::Create(workspace) => core_meta::Input::Create(workspace),
            Input::Start(start) => core_meta::Input::Start(core_meta::Start_Data {
                pane: start.pane,
                command: start.command,
                label: start.label,
            }),
            Input::Prompt(prompt) => core_meta::Input::Prompt(core_meta::Prompt_Data {
                pane: prompt.pane,
                text: prompt.text,
            }),
            Input::Press(press) => core_meta::Input::Press(core_meta::Press_Data {
                pane: press.pane,
                keys: press.keys,
            }),
            Input::Close(pane) => core_meta::Input::Close(pane),
            Input::List(session) => core_meta::Input::List(session),
            Input::Subscribe(session) => core_meta::Input::Subscribe(session),
        };
        meta_call::Input::Call(meta_call::Call_Data {
            caller,
            meta_input: meta_payload::Input(meta_input),
        })
    }
}

impl Answered for meta_call::Output {
    type Output = meta_signal_capsule_nexus::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        use core_meta_capsule_nexus as core_meta;
        use meta_signal_capsule_nexus::Output;
        match response {
            meta_call::Output::Answered(output) => Ok(match output.0 {
                core_meta::Output::Configured(configured) => {
                    Output::Configured(meta_signal_capsule_nexus::Configured_Data {
                        set: configured.set,
                        keeper: configured.keeper,
                        readiness: configured.readiness,
                    })
                }
                core_meta::Output::Created(outcome) => Output::Created(outcome),
                core_meta::Output::Started(outcome) => Output::Started(outcome),
                core_meta::Output::Prompted(outcome) => Output::Prompted(outcome),
                core_meta::Output::Pressed(outcome) => Output::Pressed(outcome),
                core_meta::Output::Closed(outcome) => Output::Closed(outcome),
                core_meta::Output::Listed(outcome) => Output::Listed(outcome),
                core_meta::Output::Subscribed(frame) => Output::Subscribed(frame),
                core_meta::Output::ConfigureRefused(refusal) => Output::ConfigureRefused(refusal),
                core_meta::Output::SubscribeRefused(outcome) => Output::SubscribeRefused(outcome),
                core_meta::Output::Unobserved(unobserved) => Output::Unobserved(unobserved),
            }),
            meta_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_call_contracts_greet_with_different_digests() {
        assert_ne!(
            crate::public_call::Input::contract_digest(),
            crate::meta_call::Input::contract_digest()
        );
    }

    /// One rule for both sockets: the greeting is the digest of the call
    /// file and the payload contract it carries.
    #[test]
    fn each_greeting_is_the_digest_of_its_call_file_and_the_payload_contract_it_carries() {
        use signal::Handshake;
        assert_eq!(
            crate::public_call::Input::greeting(),
            Handshake::of_source(&[PUBLIC_CALL_ETHOS, signal_capsule_nexus::ETHOS].concat())
        );
        assert_eq!(
            crate::meta_call::Input::greeting(),
            Handshake::of_source(&[META_CALL_ETHOS, core_meta_capsule_nexus::ETHOS].concat())
        );
    }

    /// 0.12.5 greeted with the digest of the call file alone, and both call
    /// files are as they were then. Its greetings are not this release's: the
    /// meta greeting, whose payload contract changed, and the ordinary one,
    /// whose contract did not, by the same rule.
    #[test]
    fn the_greetings_of_the_predecessor_are_not_this_releases() {
        use signal::Handshake;
        assert_ne!(
            crate::meta_call::Input::greeting(),
            Handshake::of_source(META_CALL_ETHOS)
        );
        assert_ne!(
            crate::public_call::Input::greeting(),
            Handshake::of_source(PUBLIC_CALL_ETHOS)
        );
    }

    /// The meta surface's pane inputs reach the daemon as they were asked,
    /// with the caller the translator attached, and each answer comes back
    /// under the name it was given.
    #[test]
    fn every_meta_pane_input_is_enveloped_whole_and_its_answer_read_back() {
        use core_meta_capsule_nexus as core_meta;
        use meta_signal_capsule_nexus as public;
        use signal_capsule_nexus::{
            AgentKind, AgentName, Command, Executable, Keys, Label, Outcome, Pane, PaneId, Root,
            Session, Text, Workspace,
        };
        let caller = Caller {
            user_id: shared_translator::UserId(1001),
            process_id: shared_translator::ProcessId(42),
        };
        let session = Session("main".into());
        let pane = Pane {
            session: session.clone(),
            pane_id: PaneId("w:p".into()),
        };
        let workspace = Workspace {
            session: session.clone(),
            root: Root("/work".into()),
            variable_vector: Vec::new(),
        };
        let command = Command {
            agent_name: AgentName("probe".into()),
            agent_kind: AgentKind::Codex,
            executable: Executable::Configured,
            string_vector: Vec::new(),
        };
        let (label, text, keys) = (
            Label("probe".into()),
            Text("hello".into()),
            Keys(vec!["Enter".into()]),
        );
        for (asked, carried) in [
            (
                public::Input::Create(workspace.clone()),
                core_meta::Input::Create(workspace),
            ),
            (
                public::Input::Start(public::Start_Data {
                    pane: pane.clone(),
                    command: command.clone(),
                    label: label.clone(),
                }),
                core_meta::Input::Start(core_meta::Start_Data {
                    pane: pane.clone(),
                    command,
                    label,
                }),
            ),
            (
                public::Input::Prompt(public::Prompt_Data {
                    pane: pane.clone(),
                    text: text.clone(),
                }),
                core_meta::Input::Prompt(core_meta::Prompt_Data {
                    pane: pane.clone(),
                    text,
                }),
            ),
            (
                public::Input::Press(public::Press_Data {
                    pane: pane.clone(),
                    keys: keys.clone(),
                }),
                core_meta::Input::Press(core_meta::Press_Data {
                    pane: pane.clone(),
                    keys,
                }),
            ),
            (
                public::Input::Close(pane.clone()),
                core_meta::Input::Close(pane.clone()),
            ),
            (
                public::Input::List(session.clone()),
                core_meta::Input::List(session.clone()),
            ),
            (
                public::Input::Subscribe(session.clone()),
                core_meta::Input::Subscribe(session),
            ),
        ] {
            let meta_call::Input::Call(call) = meta_call::Input::enveloped(caller.clone(), asked);
            assert_eq!(call.caller, caller);
            assert_eq!(call.meta_input.0, carried);
        }
        let unobserved = nexus::Unobserved::Unsubmitted;
        for (answered, read) in [
            (
                core_meta::Output::Created(Outcome::Created(pane.clone())),
                public::Output::Created(Outcome::Created(pane.clone())),
            ),
            (
                core_meta::Output::Started(Outcome::Done),
                public::Output::Started(Outcome::Done),
            ),
            (
                core_meta::Output::Prompted(Outcome::Done),
                public::Output::Prompted(Outcome::Done),
            ),
            (
                core_meta::Output::Pressed(Outcome::Done),
                public::Output::Pressed(Outcome::Done),
            ),
            (
                core_meta::Output::Closed(Outcome::Done),
                public::Output::Closed(Outcome::Done),
            ),
            (
                core_meta::Output::Listed(Outcome::Listed(Vec::new())),
                public::Output::Listed(Outcome::Listed(Vec::new())),
            ),
            (
                core_meta::Output::Subscribed(signal::Frame::Opened(signal_capsule_nexus::Panes(
                    Vec::new(),
                ))),
                public::Output::Subscribed(signal::Frame::Opened(signal_capsule_nexus::Panes(
                    Vec::new(),
                ))),
            ),
            (
                core_meta::Output::SubscribeRefused(Outcome::Unknown(pane.clone())),
                public::Output::SubscribeRefused(Outcome::Unknown(pane)),
            ),
            (
                core_meta::Output::Unobserved(unobserved.clone()),
                public::Output::Unobserved(unobserved),
            ),
        ] {
            let response = meta_call::Output::Answered(meta_payload::Output(answered));
            assert_eq!(
                <meta_call::Output as Answered>::answered(response).expect("an answer"),
                read
            );
        }
    }

    #[test]
    fn sockets_are_named_after_the_capsule_nexus() {
        let names = crate::socket_names();
        assert_eq!(names.public_nexus_socket.0, "capsule.sock");
        assert_eq!(names.meta_nexus_socket.0, "capsule-meta.sock");
        assert_eq!(names.public_translator_socket.0, "capsule-translator.sock");
        assert_eq!(
            names.meta_translator_socket.0,
            "capsule-meta-translator.sock"
        );
    }
}
