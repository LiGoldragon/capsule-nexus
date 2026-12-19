#![cfg(feature = "text")]
//! The Capsule's translator on the library: text read into an input and
//! carried whole to the Nexus, and the Nexus's output written back as text,
//! on both text lanes. The Nexus here is a socket that answers one call.

use capsule_nexus_translator::CapsuleTranslator;
use capsule_nexus_wire::{meta_call, meta_payload, public_call, public_payload};
use shared_translator::placement::Place;
use shared_translator::{
    FrameCapacity, FrameReading, FrameWriting, Restorable, Signal, Signalizable,
};
use signal::{Contracted, Delivery, Dispatch};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use translator_client::{TextClient, TextLane, TextRequesting};
use translator_serving::{Connection, ConnectionServing, Endpoint, ValidTextBudget};

const MAXIMUM_SIGNAL_BYTES: usize = signal::MAXIMUM_SIGNAL_BYTES;

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// One place's runtime directory, holding the Nexus's and the translator's
/// sockets under the names the Capsule Nexus gives them.
struct Fixture {
    directory: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "capsule-translating-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).expect("fixture directory");
        Self { directory }
    }

    fn place(&self) -> Place {
        let runtime = self.directory.to_string_lossy().into_owned();
        Place {
            place_name: shared_translator::placement::PlaceName("test".into()),
            runtime: shared_translator::placement::Runtime(runtime.clone()),
            state: shared_translator::placement::State(runtime),
        }
    }

    /// A Nexus socket that greets, answers the one call opened on it with
    /// what `answer` makes of it, and ends the exchange.
    fn nexus<Call, Response>(
        &self,
        socket: &str,
        answer: impl FnOnce(Call) -> Response + Send + 'static,
    ) -> std::thread::JoinHandle<()>
    where
        Call: Contracted + rkyv::Archive + Send + 'static,
        Signal<Dispatch<Call>>: Restorable<Dispatch<Call>>,
        Response: rkyv::Archive + Send + 'static,
        Delivery<Response>: Signalizable,
    {
        let listener = UnixListener::bind(self.directory.join(socket)).expect("Nexus socket");
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("Nexus connection");
            let capacity = FrameCapacity::from(MAXIMUM_SIGNAL_BYTES);
            let greeting = Signal::<Dispatch<Call>>::from(Vec::from(
                stream.read_frame(capacity).expect("greeting"),
            ))
            .restore()
            .expect("restore greeting");
            let Dispatch::Greet(greeting) = greeting else {
                panic!("the translator greets first");
            };
            stream
                .write_frame(
                    &Delivery::<Response>::Greeted(Call::receipt(&greeting))
                        .signalize()
                        .expect("receipt signal"),
                    capacity,
                )
                .expect("receipt");
            let query = Signal::<Dispatch<Call>>::from(Vec::from(
                stream.read_frame(capacity).expect("typed call"),
            ))
            .restore()
            .expect("restore call");
            let Dispatch::Query(query) = query else {
                panic!("the translator sends its query");
            };
            let response = Delivery::Answer(answer(query))
                .signalize()
                .expect("response signal");
            stream.write_frame(&response, capacity).expect("response");
            stream
                .write_frame(
                    &Delivery::<Response>::End(signal::Conclusion::Completed)
                        .signalize()
                        .expect("end signal"),
                    capacity,
                )
                .expect("the exchange's end");
        })
    }

    /// Sends `text` on `lane` to the Capsule's translator, served once as its
    /// socket `endpoint`, and hands back every text answered, to the
    /// exchange's end.
    fn request(&self, endpoint: Endpoint, lane: TextLane, text: &str) -> Vec<String> {
        let names = capsule_nexus_wire::socket_names();
        let socket = self.directory.join(match endpoint {
            Endpoint::Public => names.public_translator_socket.0,
            Endpoint::Meta => names.meta_translator_socket.0,
        });
        let listener = UnixListener::bind(&socket).expect("translator socket");
        let place = self.place();
        let serving = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("translator connection");
            let budget = ValidTextBudget {
                nodes: 4096,
                depth: 32,
            };
            Connection {
                translator: &CapsuleTranslator,
                place: &place,
                endpoint,
                admission: nexus_exchange::ValidAdmission {
                    deadline: Duration::from_secs(1),
                    frame_capacity: MAXIMUM_SIGNAL_BYTES,
                    retry_delay: Duration::from_millis(5),
                },
                budget,
            }
            .serve(&mut stream)
            .expect("translator request");
        });
        let mut answers = Vec::new();
        TextClient {
            socket,
            lane,
            admission_limit: MAXIMUM_SIGNAL_BYTES,
        }
        .request_stream(text, |answer| {
            answers.push(answer.to_owned());
            true
        })
        .expect("text answers, ended");
        serving.join().expect("translator thread");
        answers
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[test]
fn ordinary_text_is_read_into_an_input_and_its_output_written_back_as_text() {
    use capsule::signal::{Input, Output, Session};
    let fixture = Fixture::new();
    let nexus = fixture.nexus("capsule.sock", |call: public_call::Input| {
        let public_call::Input::Call(call) = call;
        assert_eq!(call.caller.process_id.0, i64::from(std::process::id()));
        assert_eq!(call.public_input.0, Input::List(Session("main".into())));
        public_call::Output::Answered(public_payload::Output(Output::Listed(vec![])))
    });
    assert_eq!(
        fixture.request(Endpoint::Public, TextLane::PublicText, "List.main"),
        ["Listed.[]"]
    );
    nexus.join().expect("Nexus thread");
}

/// A Prompt carries its message as the contract that declares it writes it,
/// and the Nexus's answer is written back as it stands.
#[test]
fn a_prompt_is_carried_whole_to_the_nexus_and_its_answer_written_back() {
    use capsule::signal::{Input, Output, Pane, PaneId, Prompt_Data, Session};
    use message::signal::Message;
    let fixture = Fixture::new();
    let pane = Pane {
        session: Session("main".into()),
        pane_id: PaneId("3".into()),
    };
    let prompt = Input::Prompt(Prompt_Data {
        pane,
        message: Message::Notice("The fix is landed.".into()),
    });
    let carried = prompt.clone();
    let nexus = fixture.nexus("capsule.sock", move |call: public_call::Input| {
        let public_call::Input::Call(call) = call;
        assert_eq!(call.public_input.0, carried);
        public_call::Output::Answered(public_payload::Output(Output::Unprompted(3)))
    });
    assert_eq!(
        fixture.request(
            Endpoint::Public,
            TextLane::PublicText,
            "Prompt.{ { main 3 } Notice.«The fix is landed.» }"
        ),
        ["Unprompted.3"]
    );
    nexus.join().expect("Nexus thread");
}

/// A Start is read with its Harness and Model as variants, and the Nexus's
/// answer is the pane it started.
#[test]
fn a_start_is_read_into_its_variants_and_its_pane_written_back() {
    use capsule::signal::{
        Directory, Harness, Input, Model, Output, Pane, PaneId, QuintupleEffort, Session,
        Start_Data,
    };
    use loom::{Aspect, Domain, Faculty, ThreadName};
    let fixture = Fixture::new();
    let nexus = fixture.nexus("capsule.sock", |call: public_call::Input| {
        let public_call::Input::Call(call) = call;
        assert_eq!(
            call.public_input.0,
            Input::Start(Start_Data {
                session: Session("main".into()),
                thread_name: ThreadName {
                    domain: Domain("Capsule".into()),
                    aspect: Aspect::Spiritual(Faculty("Design".into())),
                },
                harness: Harness::Claude,
                model: Model::Fable(QuintupleEffort::ExtraHigh),
                directory: Directory("/home/li/primary".into()),
                launch_option: None,
            })
        );
        public_call::Output::Answered(public_payload::Output(Output::Started(Pane {
            session: Session("main".into()),
            pane_id: PaneId("3".into()),
        })))
    });
    assert_eq!(
        fixture.request(
            Endpoint::Public,
            TextLane::PublicText,
            "Start.{ main { Capsule Spiritual.Design } Claude Fable.ExtraHigh /home/li/primary None }"
        ),
        ["Started.{ main 3 }"]
    );
    nexus.join().expect("Nexus thread");
}

/// The herdr path is a value of the Nexus's, so a translator keeps nothing:
/// it is carried to the Nexus as every meta input is, and the Nexus's answer
/// is written back as it stands.
#[test]
fn every_meta_input_is_carried_whole_to_the_nexus() {
    use capsule::meta::{Input, Output, Set};
    use capsule::signal::{Herdr, Latest, Milliseconds, ModelId, Program};
    for (text, set) in [
        (
            "Configure.Herdr.{ /usr/bin/herdr 120000 }",
            Set::Herdr(Herdr {
                program: Program("/usr/bin/herdr".into()),
                milliseconds: Milliseconds(120_000),
            }),
        ),
        (
            "Configure.Latest.Astra.gpt-6.4-astra",
            Set::Latest(Latest::Astra(ModelId("gpt-6.4-astra".into()))),
        ),
    ] {
        let fixture = Fixture::new();
        let configured = Output::Configured(set.clone());
        let nexus = fixture.nexus("capsule-meta.sock", move |call: meta_call::Input| {
            let meta_call::Input::Call(call) = call;
            assert_eq!(call.caller.process_id.0, i64::from(std::process::id()));
            assert_eq!(call.meta_input.0, Input::Configure(set));
            meta_call::Output::Answered(meta_payload::Output(Output::Configured(
                match call.meta_input.0 {
                    Input::Configure(set) => set,
                },
            )))
        });
        assert_eq!(
            fixture.request(Endpoint::Meta, TextLane::MetaText, text),
            [shared_translator::encode(&configured)]
        );
        nexus.join().expect("Nexus thread");
    }
}

/// A Start's Launch is its last field: `None`, or `Some` of a Begin or a
/// Resume with a session id.
#[test]
fn a_starts_launch_is_read_as_its_option_of_begin_or_resume() {
    use capsule::signal::{
        Directory, Harness, Input, Model, Output, Pane, PaneId, Session, SextupleEffort, Start_Data,
    };
    use harness::{Launch, SessionId};
    use loom::{Aspect, Domain, Faculty, ThreadName};
    for (text, launch) in [
        ("Some.Begin.abc-1", Launch::Begin(SessionId("abc-1".into()))),
        (
            "Some.Resume.abc-1",
            Launch::Resume(SessionId("abc-1".into())),
        ),
    ] {
        let fixture = Fixture::new();
        let expected = launch.clone();
        let nexus = fixture.nexus("capsule.sock", move |call: public_call::Input| {
            let public_call::Input::Call(call) = call;
            assert_eq!(
                call.public_input.0,
                Input::Start(Start_Data {
                    session: Session("main".into()),
                    thread_name: ThreadName {
                        domain: Domain("Capsule".into()),
                        aspect: Aspect::Somatic(Faculty("Code".into())),
                    },
                    harness: Harness::Codex,
                    model: Model::Sol(SextupleEffort::Ultra),
                    directory: Directory("/work".into()),
                    launch_option: Some(expected),
                })
            );
            public_call::Output::Answered(public_payload::Output(Output::Started(Pane {
                session: Session("main".into()),
                pane_id: PaneId("3".into()),
            })))
        });
        assert_eq!(
            fixture.request(
                Endpoint::Public,
                TextLane::PublicText,
                &format!(
                    "Start.{{ main {{ Capsule Somatic.Code }} Codex Sol.Ultra /work {text} }}"
                )
            ),
            ["Started.{ main 3 }"],
            "{launch:?}"
        );
        nexus.join().expect("Nexus thread");
    }
}
