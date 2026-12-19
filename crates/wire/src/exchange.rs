//! Both Capsule Nexus sockets speak `signal`'s exchange layer, which
//! `nexus-exchange` frames and `nexus-serving` serves.
//!
//! The query of every exchange is the Call with its Caller:
//! `public_call::Input` on the public socket, `meta_call::Input` on the meta
//! socket. Each greets with its generated digest, which covers its
//! call declaration and the wire types it imports, transitively.

use crate::{meta_call, meta_payload, public_call, public_payload};
use shared_translator::Caller;
use translator_contract::{Answered, Enveloping, NexusFailure};

impl Enveloping for public_call::Input {
    type Caller = Caller;
    type Input = capsule::signal::Input;
    type Response = public_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        public_call::Input::Call(public_call::Call_Data {
            caller,
            public_input: public_payload::Input(input),
        })
    }
}

impl Answered for public_call::Output {
    type Output = capsule::signal::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        match response {
            public_call::Output::Answered(output) => Ok(output.0),
            public_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

impl Enveloping for meta_call::Input {
    type Caller = Caller;
    type Input = capsule::meta::Input;
    type Response = meta_call::Output;

    fn enveloped(caller: Caller, input: Self::Input) -> Self {
        meta_call::Input::Call(meta_call::Call_Data {
            caller,
            meta_input: meta_payload::Input(input),
        })
    }
}

impl Answered for meta_call::Output {
    type Output = capsule::meta::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        match response {
            meta_call::Output::Answered(output) => Ok(output.0),
            meta_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};

    /// Pin the canonical declarations separately from their dependencies.
    /// Each call must carry both the caller namespace and its own payload
    /// Library, and each payload the contract it carries.
    #[test]
    fn each_greeting_covers_its_payload_and_shared_caller() {
        let public_payload = Handshake::composed(
            ContractDigest(7_328_106_519_005_269_830),
            &[capsule::signal::DIGEST],
        );
        let meta_payload = Handshake::composed(
            ContractDigest(-4_548_274_327_712_766_028),
            &[capsule::meta::DIGEST],
        );
        assert_eq!(
            public_call::Input::greeting().contract_digest,
            Handshake::composed(
                ContractDigest(7_904_873_551_707_240_705),
                &[shared_translator::DIGEST, public_payload],
            ),
        );
        assert_eq!(
            meta_call::Input::greeting().contract_digest,
            Handshake::composed(
                ContractDigest(3_475_265_970_682_560_733),
                &[shared_translator::DIGEST, meta_payload],
            ),
        );
    }

    /// The public contract covers the stand-in message and Loom contracts, the
    /// harness library and the Nexus's, and the meta contract covers the public
    /// one, so a change in any of them changes the greeting.
    #[test]
    fn the_contracts_cover_what_they_import() {
        assert_eq!(
            capsule::signal::DIGEST,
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
            capsule::meta::DIGEST,
            Handshake::composed(
                ContractDigest(-5_931_411_499_486_824_252),
                &[capsule::signal::DIGEST],
            ),
        );
    }

    /// These two values identify the 1.1.0 wire to outside clients.
    #[test]
    fn both_sockets_greet_the_release_peer() {
        let public = Handshake {
            contract_digest: ContractDigest(-4_786_689_020_765_508_702),
        };
        let meta = Handshake {
            contract_digest: ContractDigest(-5_702_562_799_808_329_670),
        };
        assert_eq!(
            public_call::Input::receipt(&public),
            HandshakeReceipt::Greeted(public.contract_digest)
        );
        assert_eq!(
            meta_call::Input::receipt(&meta),
            HandshakeReceipt::Greeted(meta.contract_digest)
        );
    }

    /// Peers on 0.12.8, on 1.0.0 and on 1.0.1 and 1.0.2 greeted with their own
    /// digests. The new receiver returns its own digest to each of them.
    #[test]
    fn both_sockets_refuse_the_predecessors_with_the_current_digest() {
        for (old_public, old_meta) in [
            (3_954_104_776_897_008_619, -4_411_439_462_134_814_759),
            (3_670_452_718_644_902_924, 3_604_744_331_957_054_185),
            (-51_456_225_404_318_977, 2_503_255_465_091_722_664),
        ] {
            let old_public = Handshake {
                contract_digest: ContractDigest(old_public),
            };
            let old_meta = Handshake {
                contract_digest: ContractDigest(old_meta),
            };
            assert_eq!(
                public_call::Input::receipt(&old_public),
                HandshakeReceipt::ContractMismatch(public_call::DIGEST)
            );
            assert_eq!(
                meta_call::Input::receipt(&old_meta),
                HandshakeReceipt::ContractMismatch(meta_call::DIGEST)
            );
        }
    }

    #[test]
    fn neither_socket_accepts_the_others_greeting() {
        assert_eq!(
            public_call::Input::receipt(&meta_call::Input::greeting()),
            HandshakeReceipt::ContractMismatch(public_call::DIGEST)
        );
        assert_eq!(
            meta_call::Input::receipt(&public_call::Input::greeting()),
            HandshakeReceipt::ContractMismatch(meta_call::DIGEST)
        );
    }

    fn caller() -> Caller {
        Caller {
            user_id: shared_translator::UserId(1001),
            process_id: shared_translator::ProcessId(42),
        }
    }

    /// Each input reaches the Nexus as it was asked, with the caller the
    /// translator attached, and each answer comes back as the Nexus gave it.
    #[test]
    fn a_public_input_is_enveloped_whole_and_its_answer_read_back() {
        use capsule::signal::{Input, Output, Pane, PaneId, Session};
        let pane = Pane {
            session: Session("main".into()),
            pane_id: PaneId("w:p".into()),
        };
        let public_call::Input::Call(call) =
            public_call::Input::enveloped(caller(), Input::Close(pane.clone()));
        assert_eq!(call.caller, caller());
        assert_eq!(call.public_input.0, Input::Close(pane));
        let answered = public_call::Output::Answered(public_payload::Output(Output::Closed));
        assert_eq!(
            <public_call::Output as Answered>::answered(answered).expect("an answer"),
            Output::Closed
        );
        let failed = public_call::Output::Failed("refused".into());
        assert_eq!(
            <public_call::Output as Answered>::answered(failed)
                .expect_err("a failure")
                .0,
            "refused"
        );
    }

    #[test]
    fn a_meta_input_is_enveloped_whole_and_its_answer_read_back() {
        use capsule::meta::{Input, Output, Set};
        use capsule::signal::{Herdr, Milliseconds, Program};
        let set = Set::Herdr(Herdr {
            program: Program("/example/bin/herdr".into()),
            milliseconds: Milliseconds(120_000),
        });
        let meta_call::Input::Call(call) =
            meta_call::Input::enveloped(caller(), Input::Configure(set.clone()));
        assert_eq!(call.caller, caller());
        assert_eq!(call.meta_input.0, Input::Configure(set.clone()));
        let answered =
            meta_call::Output::Answered(meta_payload::Output(Output::Configured(set.clone())));
        assert_eq!(
            <meta_call::Output as Answered>::answered(answered).expect("an answer"),
            Output::Configured(set)
        );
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

    #[test]
    fn the_configuration_file_is_named_for_the_capsule() {
        assert_eq!(
            crate::CONFIGURATION_FILE_NAME,
            "capsule-configuration.signal"
        );
    }
}
