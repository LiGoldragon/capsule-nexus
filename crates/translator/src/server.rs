//! Capsule's public and meta adapters. The shared serving and client crates
//! own the two sockets and all text framing. The v0 live parser budget is
//! local; the operands of an external effect are not.
use capsule_nexus_wire::{meta_call, meta_payload, public_call, public_payload, CapsuleNexus};
use core_meta_capsule_nexus::CoreSet;
use meta_signal_capsule_nexus::Set;
use shared_translator::Caller;
use translator_emission::Emittable;
use translator_serving::{
    DepthLimit, EmissionAnswering, MetaTranslating, NexusFailure, NodeLimit, PublicTranslating,
    Settling, TextBudgeting, TextLimits, Translator, TranslatorBootstrap, ValidTextBudget,
};

pub struct CapsuleTranslator {
    budget: std::sync::RwLock<ParserBudget>,
}

#[derive(Clone, Copy)]
pub struct ParserBudget(ValidTextBudget);

impl TextBudgeting for ParserBudget {
    fn text_budget(&self) -> ValidTextBudget {
        self.0
    }
}

impl TryFrom<&TranslatorBootstrap> for CapsuleTranslator {
    type Error = &'static str;

    fn try_from(bootstrap: &TranslatorBootstrap) -> Result<Self, Self::Error> {
        ValidTextBudget::try_from(&bootstrap.text_limits).map(Self::from)
    }
}

impl From<ValidTextBudget> for CapsuleTranslator {
    fn from(budget: ValidTextBudget) -> Self {
        Self {
            budget: std::sync::RwLock::new(ParserBudget(budget)),
        }
    }
}

impl Translator for CapsuleTranslator {
    type Component = CapsuleNexus;
    type Ready = ParserBudget;

    fn ready(&self) -> Option<Self::Ready> {
        Some(*self.budget.read().unwrap_or_else(|e| e.into_inner()))
    }
}

impl PublicTranslating for CapsuleTranslator {
    type PublicInput = signal_capsule_nexus::Input;
    type PublicOutput = signal_capsule_nexus::Output;
    type PublicCall = public_call::Input;
    type PublicResponse = public_call::Output;

    fn public_call(caller: Caller, input: signal_capsule_nexus::Input) -> public_call::Input {
        public_call::Input::Call(public_call::Call_Data {
            caller,
            public_input: public_payload::Input(input),
        })
    }

    fn public_answered(
        response: public_call::Output,
    ) -> Result<signal_capsule_nexus::Output, NexusFailure> {
        match response {
            public_call::Output::Answered(output) => Ok(output.0),
            public_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }
}

impl MetaTranslating for CapsuleTranslator {
    type MetaInput = meta_signal_capsule_nexus::Input;
    type MetaOutput = meta_signal_capsule_nexus::Output;
    type NexusMetaInput = CoreSet;
    type MetaCall = meta_call::Input;
    type MetaResponse = meta_call::Output;

    /// The text parser belongs to the v0 front. All effect settings go to the Nexus.
    fn settle(&self, input: Self::MetaInput) -> Settling<Self::MetaOutput, CoreSet> {
        let meta_signal_capsule_nexus::Input::Configure(setting) = input;
        match setting {
            Set::TextBudget(value) => {
                use meta_signal_capsule_nexus::{
                    ConfigurationRefusal, Configured_Data, Invalid_Data, Message, Output, Owner,
                    Readiness, SettingName,
                };
                let limits = TextLimits {
                    node_limit: NodeLimit(value.node_limit.0),
                    depth_limit: DepthLimit(value.depth_limit.0),
                };
                Settling::Answered(match ValidTextBudget::try_from(&limits) {
                    Ok(budget) => {
                        *self.budget.write().unwrap_or_else(|e| e.into_inner()) =
                            ParserBudget(budget);
                        Output::Configured(Configured_Data {
                            set: Set::TextBudget(value),
                            owner: Owner::Translator,
                            readiness: Readiness::Ready,
                        })
                    }
                    Err(reason) => {
                        Output::ConfigureRefused(ConfigurationRefusal::Invalid(Invalid_Data {
                            owner: Owner::Translator,
                            setting_name: SettingName::TextBudget,
                            message: Message(reason.into()),
                        }))
                    }
                })
            }
            Set::HerdrPath(value) => Settling::Forwarded(CoreSet::HerdrPath(value)),
            Set::CallTimeout(value) => Settling::Forwarded(CoreSet::CallTimeout(value)),
            Set::OutputLimit(value) => Settling::Forwarded(CoreSet::OutputLimit(value)),
            Set::StartTimeout(value) => Settling::Forwarded(CoreSet::StartTimeout(value)),
            Set::Polling(value) => Settling::Forwarded(CoreSet::Polling(value)),
            Set::FrameCapacity(value) => Settling::Forwarded(CoreSet::FrameCapacity(value)),
            Set::TransportTimeout(value) => Settling::Forwarded(CoreSet::TransportTimeout(value)),
            Set::SubscriberCapacity(value) => {
                Settling::Forwarded(CoreSet::SubscriberCapacity(value))
            }
            Set::Peer(value) => Settling::Forwarded(CoreSet::Peer(value)),
            Set::RemovePeer(value) => Settling::Forwarded(CoreSet::RemovePeer(value)),
        }
    }

    fn meta_call(caller: Caller, input: CoreSet) -> meta_call::Input {
        meta_call::Input::Call(meta_call::Call_Data {
            caller,
            meta_input: meta_payload::Input(core_meta_capsule_nexus::Input::Configure(input)),
        })
    }

    fn meta_answered(
        &self,
        response: meta_call::Output,
    ) -> Result<meta_signal_capsule_nexus::Output, NexusFailure> {
        match response {
            meta_call::Output::Answered(output) => Ok(match output.0 {
                core_meta_capsule_nexus::Output::Configured(configured) => {
                    meta_signal_capsule_nexus::Output::Configured(
                        meta_signal_capsule_nexus::Configured_Data {
                            set: public_setting(configured.core_set),
                            owner: meta_signal_capsule_nexus::Owner::Nexus,
                            readiness: configured.readiness,
                        },
                    )
                }
                core_meta_capsule_nexus::Output::ConfigureRefused(refusal) => {
                    meta_signal_capsule_nexus::Output::ConfigureRefused(refusal)
                }
            }),
            meta_call::Output::Failed(message) => Err(NexusFailure(message)),
        }
    }

    /// The meta contract has no subscription to carry a change into.
    fn announced(
        &self,
        _answered: &meta_signal_capsule_nexus::Output,
    ) -> Option<meta_signal_capsule_nexus::Output> {
        None
    }
}

impl EmissionAnswering for CapsuleTranslator {
    type Emission = emission_capsule_nexus::Input;
    type Outcome = emission_capsule_nexus::Output;

    fn emitted(
        &self,
        _budget: &ParserBudget,
        emission: emission_capsule_nexus::Input,
    ) -> emission_capsule_nexus::Output {
        let emission_capsule_nexus::Input::Emit(call) = emission;
        emission_capsule_nexus::Output::Emitted(call.emit())
    }
}

fn public_setting(setting: CoreSet) -> Set {
    match setting {
        CoreSet::HerdrPath(value) => Set::HerdrPath(value),
        CoreSet::CallTimeout(value) => Set::CallTimeout(value),
        CoreSet::OutputLimit(value) => Set::OutputLimit(value),
        CoreSet::StartTimeout(value) => Set::StartTimeout(value),
        CoreSet::Polling(value) => Set::Polling(value),
        CoreSet::FrameCapacity(value) => Set::FrameCapacity(value),
        CoreSet::TransportTimeout(value) => Set::TransportTimeout(value),
        CoreSet::SubscriberCapacity(value) => Set::SubscriberCapacity(value),
        CoreSet::Peer(value) => Set::Peer(value),
        CoreSet::RemovePeer(value) => Set::RemovePeer(value),
    }
}

#[cfg(test)]
mod tests {
    const MAXIMUM_SIGNAL_BYTES: usize = signal::MAXIMUM_SIGNAL_BYTES;
    use super::*;
    use shared_translator::placement::Place;
    use shared_translator::FrameCapacity;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::time::{Duration, Instant};
    use translator_client::{TextClient, TextLane, TextRequesting};
    use translator_serving::{Connection, ConnectionServing, Endpoint, MetaSubscriptions};

    fn place(runtime: &str) -> Place {
        Place {
            place_name: shared_translator::placement::PlaceName("test".into()),
            runtime: shared_translator::placement::Runtime(runtime.into()),
            state: shared_translator::placement::State(runtime.into()),
        }
    }

    fn admission() -> nexus_exchange::ValidAdmission {
        nexus_exchange::ValidAdmission {
            deadline: Duration::from_secs(1),
            frame_capacity: MAXIMUM_SIGNAL_BYTES,
            retry_delay: Duration::from_millis(5),
        }
    }

    /// Serves one request, unpaired, as the translator socket `endpoint`.
    fn serve(
        stream: &mut UnixStream,
        translator: &CapsuleTranslator,
        place: &Place,
        endpoint: Endpoint,
    ) {
        Connection {
            translator,
            place,
            endpoint,
            admission: admission(),
            bootstrap_budget: ValidTextBudget::MAXIMUM,
            nexus: None,
            subscriptions: &MetaSubscriptions::default(),
        }
        .serve(stream)
        .expect("isolated request served");
    }

    fn meta_request(translator: &CapsuleTranslator, text: &str) -> crate::transport::Frame {
        use crate::transport::{Frame, LaneReading, LaneWriting};
        use crate::transport::{Kind, Lane};
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        LaneWriting::write_lane_frame(
            &mut client,
            &Frame {
                lane: Lane::MetaText,
                kind: Kind::Request,
                payload: text.as_bytes().to_vec(),
            },
            MAXIMUM_SIGNAL_BYTES,
        )
        .expect("request frame");
        serve(&mut server, translator, &place("/tmp"), Endpoint::Meta);
        LaneReading::read_lane_frame(&mut client, MAXIMUM_SIGNAL_BYTES).expect("response frame")
    }

    #[test]
    fn meta_lane_is_rejected_on_the_public_endpoint() {
        use crate::transport::{Frame, LaneReading, LaneWriting};
        use crate::transport::{Kind, Lane};
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        LaneWriting::write_lane_frame(
            &mut client,
            &Frame {
                lane: Lane::MetaText,
                kind: Kind::Request,
                payload: b"Configure.HerdrPath./bin/true".to_vec(),
            },
            MAXIMUM_SIGNAL_BYTES,
        )
        .expect("request frame");
        serve(
            &mut server,
            &CapsuleTranslator::from(ValidTextBudget::MAXIMUM),
            &place("/tmp"),
            Endpoint::Public,
        );
        assert_eq!(
            LaneReading::read_lane_frame(&mut client, MAXIMUM_SIGNAL_BYTES)
                .expect("response")
                .kind,
            Kind::Failed
        );
    }

    #[test]
    fn malformed_meta_request_is_failed_and_next_valid_set_is_answered() {
        use crate::transport::Kind;
        let translator = CapsuleTranslator::from(ValidTextBudget::MAXIMUM);
        let malformed = meta_request(&translator, "this is not datom");
        assert_eq!(malformed.kind, Kind::Failed);

        let query = meta_signal_capsule_nexus::Input::Configure(
            meta_signal_capsule_nexus::Set::TextBudget(meta_signal_capsule_nexus::BudgetValue {
                node_limit: meta_signal_capsule_nexus::NodeLimit(32),
                depth_limit: meta_signal_capsule_nexus::DepthLimit(8),
            }),
        );
        let answered = meta_request(&translator, &shared_translator::encode(&query));
        assert_eq!(answered.kind, Kind::Answered);
        let text = std::str::from_utf8(&answered.payload).expect("UTF-8 response");
        assert!(text.starts_with("Configured."), "{text}");
    }

    #[test]
    fn public_start_stream_waits_for_the_delayed_nexus_answer() {
        use shared_translator::{FrameReading, FrameWriting, Restorable, Signal, Signalizable};

        let directory =
            std::env::temp_dir().join(format!("herdr-front-start-timeout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).expect("fixture directory");
        let core_path = directory.join("capsule.sock");
        let front_path = directory.join(
            capsule_nexus_wire::socket_names()
                .public_translator_socket
                .0,
        );
        let core_listener = UnixListener::bind(&core_path).expect("core fixture socket");
        let front_listener = UnixListener::bind(&front_path).expect("front fixture socket");

        let core = std::thread::spawn(move || {
            use capsule_nexus_wire::public_call::{Input, Output};
            use signal::{Answer, Contracted, Delivery, Dispatch};
            let (mut stream, _) = core_listener.accept().expect("core connection");
            let capacity = FrameCapacity::from(MAXIMUM_SIGNAL_BYTES);
            let greeting = Signal::<Dispatch<Input>>::from(Vec::from(
                stream.read_frame(capacity).expect("greeting"),
            ))
            .restore()
            .expect("restore greeting");
            let Dispatch::Greet(greeting) = greeting else {
                panic!("the translator greets first");
            };
            stream
                .write_frame(
                    &Delivery::<Output>::Greeted(Input::receipt(&greeting))
                        .signalize()
                        .expect("receipt signal"),
                    capacity,
                )
                .expect("receipt");
            let opened = Signal::<Dispatch<Input>>::from(Vec::from(
                stream.read_frame(capacity).expect("typed public Call"),
            ))
            .restore()
            .expect("restore public Call");
            let Dispatch::Open(opening) = opened else {
                panic!("the translator opens an exchange");
            };
            assert!(matches!(
                opening.query,
                Input::Call(ref data)
                    if matches!(data.public_input.0, signal_capsule_nexus::Input::Start(_))
            ));
            std::thread::sleep(Duration::from_millis(75));
            let response = Delivery::Answer(Answer {
                exchange: opening.exchange,
                response: Output::Answered(capsule_nexus_wire::public_payload::Output(
                    signal_capsule_nexus::Output::Started(signal_capsule_nexus::Outcome::Done),
                )),
            })
            .signalize()
            .expect("response signal");
            stream
                .write_frame(&response, capacity)
                .expect("delayed response");
            stream
                .write_frame(
                    &Delivery::<Output>::End(signal::Ending::completed(opening.exchange))
                        .signalize()
                        .expect("end signal"),
                    capacity,
                )
                .expect("the exchange's end");
        });

        let translator = CapsuleTranslator::from(ValidTextBudget::MAXIMUM);
        let place = place(&directory.to_string_lossy());
        let front = std::thread::spawn(move || {
            let (mut stream, _) = front_listener.accept().expect("front connection");
            Connection {
                translator: &translator,
                place: &place,
                endpoint: Endpoint::Public,
                admission: admission(),
                bootstrap_budget: ValidTextBudget {
                    nodes: 4096,
                    depth: 32,
                },
                nexus: None,
                subscriptions: &MetaSubscriptions::default(),
            }
            .serve(&mut stream)
            .expect("front request");
        });

        let began = Instant::now();
        let mut answers = Vec::new();
        TextClient {
            socket: front_path.clone(),
            lane: TextLane::PublicText,
            admission_limit: MAXIMUM_SIGNAL_BYTES,
        }
        .request_stream(
            "Start.{ { s p } { a Codex Configured [] } label }",
            |answer| {
                answers.push(answer.to_owned());
                true
            },
        )
        .expect("Start answer");
        assert!(began.elapsed() > Duration::from_millis(20));
        assert_eq!(answers, ["Started.Done"]);
        front.join().expect("front thread");
        core.join().expect("core thread");
        std::fs::remove_dir_all(directory).expect("fixture cleanup");
    }
}
