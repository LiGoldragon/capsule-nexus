//! The translator's side of the contract, against a stub herdr: a script that
//! records the arguments it was called with and answers as herdr does. Each
//! emission's exact argument line, each reply's reading, a refusal, an
//! unreadable reply, a herdr that cannot be run, one a signal ends and one that
//! outlasts its Milliseconds: the last four have no outcome.

use capsule::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, SendKeys_Data, Starting_Data, WorkspaceCreate_Data,
};
use capsule::signal::{
    Directory, Harness, Herdr, Key, Known, Milliseconds, Model, ModelId, Pane, PaneId, Program,
    QuintupleEffort, Session, SextupleEffort,
};
use harness::{Launch, SessionId};
use loom::{Aspect, Domain, Faculty, ThreadName};
use message::signal::Message;
use nexus::{Rejection, Unobserved};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use translator_contract::Emittable;

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    directory: PathBuf,
    executable: PathBuf,
    record: PathBuf,
}

impl Fixture {
    /// A herdr that records its arguments, one to a line, and then runs `body`.
    fn new(body: &str) -> Self {
        let directory = std::env::temp_dir().join(format!(
            "capsule-herdr-fixture-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).expect("create fixture directory");
        let executable = directory.join("herdr-fixture");
        let incomplete = directory.join("herdr-fixture.incomplete");
        let record = directory.join("arguments");
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n{}\n",
            record.display(),
            body
        );
        let mut writer = fs::File::create(&incomplete).expect("create fixture writer");
        writer.write_all(script.as_bytes()).expect("write fixture");
        writer.sync_all().expect("sync fixture");
        drop(writer);
        let mut permissions = fs::metadata(&incomplete)
            .expect("fixture metadata")
            .permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(&incomplete, permissions).expect("make fixture executable");
        fs::rename(&incomplete, &executable).expect("publish closed fixture executable");
        Self {
            directory,
            executable,
            record,
        }
    }

    /// A herdr that answers `reply` and exits zero.
    fn answering(reply: &str) -> Self {
        Self::new(&format!("printf '%s\\n' '{reply}'"))
    }

    fn herdr(&self) -> Herdr {
        self.herdr_within(60_000)
    }

    /// The fixture as a herdr a call of which may take `milliseconds`.
    fn herdr_within(&self, milliseconds: i64) -> Herdr {
        Herdr {
            program: Program(self.executable.to_string_lossy().into_owned()),
            milliseconds: Milliseconds(milliseconds),
        }
    }

    fn arguments(&self) -> Vec<String> {
        fs::read_to_string(&self.record)
            .expect("read recorded arguments")
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn pane(identity: &str) -> Pane {
    Pane {
        session: Session("main".into()),
        pane_id: PaneId(identity.into()),
    }
}

fn thread_name() -> ThreadName {
    ThreadName {
        domain: Domain("Test".into()),
        aspect: Aspect::Spiritual(Faculty("Capsule".into())),
    }
}

/// The thread's name written as its datom, as herdr is given it.
const THREAD_NAME_TEXT: &str = "{ Test Spiritual.Capsule }";

fn words(arguments: &[&str]) -> Vec<String> {
    arguments.iter().map(|word| (*word).to_owned()).collect()
}

const WORKSPACE_CREATED: &str = r#"{"id":"cli:workspace:create","result":{"type":"workspace_created","workspace":{},"tab":{},"root_pane":{"pane_id":"w:p","terminal_id":"t","workspace_id":"w","tab_id":"tab","focused":false,"agent_status":"unknown","revision":1}}}"#;

fn workspace_create(fixture: &Fixture) -> WorkspaceCreate_Data {
    WorkspaceCreate_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
        directory: Directory("/work".into()),
        thread_name: thread_name(),
    }
}

#[test]
fn a_workspace_is_created_without_focus_and_its_root_pane_is_the_pane_created() {
    let fixture = Fixture::answering(WORKSPACE_CREATED);
    assert_eq!(
        workspace_create(&fixture).emit(),
        Ok(Creating_Data::Created(pane("w:p")))
    );
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "workspace",
            "create",
            "--cwd",
            "/work",
            "--label",
            THREAD_NAME_TEXT,
            "--no-focus"
        ])
    );
}

#[test]
fn a_pane_reports_its_threads_name_as_the_agent_it_displays() {
    let fixture = Fixture::answering(r#"{"id":"cli:pane:report-metadata","result":{"type":"ok"}}"#);
    let emission = PaneReport_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
        thread_name: thread_name(),
    };
    assert_eq!(emission.emit(), Ok(Reporting_Data::Reported));
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "pane",
            "report-metadata",
            "w:p",
            "--source",
            "capsule",
            "--display-agent",
            THREAD_NAME_TEXT
        ])
    );
}

fn agent_start(
    fixture: &Fixture,
    harness: Harness,
    model: Model,
    pane_id: &str,
    launch_option: Option<Launch>,
) -> AgentStart_Data {
    AgentStart_Data {
        herdr: fixture.herdr(),
        pane: pane(pane_id),
        harness,
        model,
        model_id: ModelId("the-model-id".into()),
        launch_option,
    }
}

const AGENT_STARTED: &str = r#"{"id":"cli:agent:start","result":{"type":"agent_started"}}"#;

fn haiku() -> Model {
    Model::Haiku(QuintupleEffort::High)
}

#[test]
fn an_agent_is_started_under_its_kind_its_model_its_effort_and_its_pane_with_the_model_id() {
    let fixture = Fixture::answering(AGENT_STARTED);
    let emission = AgentStart_Data {
        model_id: ModelId("claude-haiku-5-5".into()),
        ..agent_start(&fixture, Harness::Claude, haiku(), "w1:p1", None)
    };
    assert_eq!(emission.emit(), Ok(Starting_Data::Started));
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "agent",
            "start",
            "claude-haiku-high-w1-p1",
            "--kind",
            "claude",
            "--pane",
            "w1:p1",
            "--",
            "--model",
            "claude-haiku-5-5",
            "--effort",
            "high"
        ])
    );
}

#[test]
fn a_codex_agent_takes_its_effort_as_a_configuration_override() {
    let fixture = Fixture::answering(AGENT_STARTED);
    let emission = AgentStart_Data {
        model_id: ModelId("gpt-6.4-astra".into()),
        ..agent_start(
            &fixture,
            Harness::Codex,
            Model::Astra(SextupleEffort::Ultra),
            "w1:p2",
            Some(Launch::Resume(SessionId("abc-1".into()))),
        )
    };
    assert_eq!(emission.emit(), Ok(Starting_Data::Started));
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "agent",
            "start",
            "codex-astra-ultra-w1-p2",
            "--kind",
            "codex",
            "--pane",
            "w1:p2",
            "--",
            "--model",
            "gpt-6.4-astra",
            "-c",
            "model_reasoning_effort=ultra",
            "resume",
            "abc-1"
        ])
    );
}

#[test]
fn an_agent_name_is_lowercase_with_dashes_and_cut_to_thirty_two_characters() {
    let fixture = Fixture::answering("true");
    let emission = agent_start(
        &fixture,
        Harness::Codex,
        Model::Sol(SextupleEffort::Medium),
        "W_1:Pane.Ünder-the-sea-and-then-some-more",
        None,
    );
    assert_eq!(emission.emit(), Ok(Starting_Data::Started));
    let arguments = fixture.arguments();
    let name = &arguments[4];
    assert_eq!(name, "codex-sol-medium-w_1-pane--nder-");
    assert_eq!(name.chars().count(), 32);
    assert_eq!(arguments[6], "codex");
}

/// Every model, at an effort of its range, by its lowercase head and the
/// harness's own word for the effort, in the agent's name and on the
/// command line.
fn every_model_with_its_effort() -> Vec<(Model, &'static str, &'static str)> {
    vec![
        (Model::Fable(QuintupleEffort::Low), "fable", "low"),
        (Model::Opus(QuintupleEffort::Medium), "opus", "medium"),
        (Model::Sonnet(QuintupleEffort::High), "sonnet", "high"),
        (Model::Haiku(QuintupleEffort::ExtraHigh), "haiku", "xhigh"),
        (Model::Astra(SextupleEffort::Max), "astra", "max"),
        (Model::Sol(SextupleEffort::Ultra), "sol", "ultra"),
        (Model::Luna(QuintupleEffort::Max), "luna", "max"),
        (Model::Terra(SextupleEffort::Low), "terra", "low"),
    ]
}

#[test]
fn every_model_is_in_the_agent_name_by_its_lowercase_head_and_its_effort_word() {
    let fixture = Fixture::answering(AGENT_STARTED);
    for (model, head, effort) in every_model_with_its_effort() {
        agent_start(&fixture, Harness::Claude, model, "w1:p1", None)
            .emit()
            .expect("started");
        let arguments = fixture.arguments();
        assert_eq!(arguments[4], format!("claude-{head}-{effort}-w1-p1"));
        assert_eq!(arguments[12..], words(&["--effort", effort])[..], "{head}");
    }
}

#[test]
fn every_effort_word_is_the_harnesss_own() {
    let fixture = Fixture::answering(AGENT_STARTED);
    for (effort, word) in [
        (SextupleEffort::Low, "low"),
        (SextupleEffort::Medium, "medium"),
        (SextupleEffort::High, "high"),
        (SextupleEffort::ExtraHigh, "xhigh"),
        (SextupleEffort::Max, "max"),
        (SextupleEffort::Ultra, "ultra"),
    ] {
        for harness in [Harness::Claude, Harness::Codex] {
            agent_start(
                &fixture,
                harness.clone(),
                Model::Astra(effort.clone()),
                "w1:p1",
                None,
            )
            .emit()
            .expect("started");
            let arguments = fixture.arguments();
            assert_eq!(
                arguments[12..],
                match harness {
                    Harness::Claude => words(&["--effort", word]),
                    Harness::Codex => words(&["-c", &format!("model_reasoning_effort={word}")]),
                }[..]
            );
        }
    }
}

#[test]
fn a_launch_goes_into_the_harnesss_own_command_line_after_the_model_and_its_effort() {
    let fixture = Fixture::answering(AGENT_STARTED);
    let begin = || Some(Launch::Begin(SessionId("abc-1".into())));
    let resume = || Some(Launch::Resume(SessionId("abc-1".into())));
    let tail = |harness, launch| {
        agent_start(&fixture, harness, haiku(), "w1:p1", launch)
            .emit()
            .expect("started");
        fixture.arguments()[10..].to_vec()
    };
    let claude = |launch: &[&str]| {
        let mut words = words(&["--model", "the-model-id", "--effort", "high"]);
        words.extend(self::words(launch));
        words
    };
    let codex = |launch: &[&str]| {
        let mut words = words(&[
            "--model",
            "the-model-id",
            "-c",
            "model_reasoning_effort=high",
        ]);
        words.extend(self::words(launch));
        words
    };
    assert_eq!(
        tail(Harness::Claude, begin()),
        claude(&["--session-id", "abc-1"])
    );
    assert_eq!(
        tail(Harness::Claude, resume()),
        claude(&["--resume", "abc-1"])
    );
    assert_eq!(tail(Harness::Claude, None), claude(&[]));
    assert_eq!(tail(Harness::Codex, resume()), codex(&["resume", "abc-1"]));
    // Codex takes no id to begin: Begin writes nothing.
    assert_eq!(tail(Harness::Codex, begin()), codex(&[]));
    assert_eq!(tail(Harness::Codex, None), codex(&[]));
}

#[test]
fn a_prompt_carries_its_message_written_as_its_datom() {
    let fixture =
        Fixture::answering(r#"{"id":"cli:agent:prompt","result":{"type":"agent_prompted"}}"#);
    let emission = AgentPrompt_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
        message: Message::Notice("The fix is landed.".into()),
    };
    assert_eq!(emission.emit(), Ok(Prompting_Data::Prompted));
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "agent",
            "prompt",
            "w:p",
            "Notice.«The fix is landed.»"
        ])
    );
    let question = AgentPrompt_Data {
        message: Message::Question("Is it landed?".into()),
        ..emission
    };
    question.emit().expect("prompted");
    assert_eq!(fixture.arguments()[5], "Question.«Is it landed?»");
}

#[test]
fn each_key_is_pressed_under_herdrs_name_for_it() {
    let fixture = Fixture::answering(r#"{"id":"cli:pane:send-keys","result":{"type":"ok"}}"#);
    let emission = SendKeys_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
        key_vector: vec![
            Key::Escape,
            Key::Enter,
            Key::Tab,
            Key::Up,
            Key::Down,
            Key::ControlC,
        ],
    };
    assert_eq!(emission.emit(), Ok(Pressing_Data::Pressed));
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "pane",
            "send-keys",
            "w:p",
            "esc",
            "enter",
            "tab",
            "up",
            "down",
            "ctrl+c"
        ])
    );
}

#[test]
fn a_pane_is_closed_by_its_id() {
    let fixture = Fixture::answering(r#"{"id":"cli:pane:close","result":{"type":"ok"}}"#);
    let emission = PaneClose_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
    };
    assert_eq!(emission.emit(), Ok(Closing_Data::Closed));
    assert_eq!(
        fixture.arguments(),
        words(&["--session", "main", "pane", "close", "w:p"])
    );
}

#[test]
fn a_listing_keeps_the_agents_that_run_a_harness_the_nexus_knows_and_reads_their_model_and_effort()
{
    let fixture = Fixture::answering(
        r#"{"id":"cli:agent:list","result":{"type":"agent_list","agents":[{"name":"claude-haiku-high-w1-p1","agent":"claude","agent_status":"idle","pane_id":"w:1","display_agent":"{ Design Spiritual.Capsule }","interactive_ready":true},{"name":"codex-sol-ultra-w1-p2","agent":"codex","agent_status":"working","pane_id":"w:2","display_agent":""},{"name":"pi-c","agent":"pi","agent_status":"idle","pane_id":"w:3","display_agent":"{ Other }"},{"name":"claude-d","agent":"claude","agent_status":"idle","pane_id":"w:4"},{"name":"none","agent":null,"agent_status":"unknown","pane_id":"w:5"},{"name":"claude-unknown-high-w1-p6","agent":"claude","agent_status":"idle","pane_id":"w:6","display_agent":"not a thread name"},{"name":"codex-haiku-high-w1-p7","agent":"claude","agent_status":"idle","pane_id":"w:7"},{"agent":"claude","agent_status":"idle","pane_id":"w:8"},{"name":"claude-haiku","agent":"claude","agent_status":"idle","pane_id":"w:9"},{"name":"claude-haiku-ultra-w1-p10","agent":"claude","agent_status":"idle","pane_id":"w:10"},{"name":"claude-haiku-fast-w1-p11","agent":"claude","agent_status":"idle","pane_id":"w:11"},{"name":"claude-astra-medium-w1-p12","agent":"codex","agent_status":"idle","pane_id":"w:12","display_agent":"{ Capsule Somatic.Code }"},{"name":"claude-haiku-high","agent":"claude","agent_status":"idle","pane_id":"w:13"}]}}"#,
    );
    let emission = AgentList_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
    };
    let known = |identity, harness, thread_name_option, model| Known {
        pane: pane(identity),
        harness,
        thread_name_option,
        model_option: model,
    };
    let design = ThreadName {
        domain: Domain("Design".into()),
        aspect: Aspect::Spiritual(Faculty("Capsule".into())),
    };
    assert_eq!(
        emission.emit(),
        Ok(Listing_Data::Listed(vec![
            known("w:1", Harness::Claude, Some(design), Some(haiku())),
            known(
                "w:2",
                Harness::Codex,
                None,
                Some(Model::Sol(SextupleEffort::Ultra))
            ),
            // Not the Capsule's shape: no model.
            known("w:4", Harness::Claude, None, None),
            // A label that is not a thread's name is no thread name.
            known("w:6", Harness::Claude, None, None),
            known("w:7", Harness::Claude, None, None),
            known("w:8", Harness::Claude, None, None),
            known("w:9", Harness::Claude, None, None),
            // An effort the model does not have, and one that is no effort.
            known("w:10", Harness::Claude, None, None),
            known("w:11", Harness::Claude, None, None),
            // The kind of the name is not the agent's.
            known(
                "w:12",
                Harness::Codex,
                Some(ThreadName {
                    domain: Domain("Capsule".into()),
                    aspect: Aspect::Somatic(Faculty("Code".into())),
                }),
                None
            ),
            // No pane after the effort.
            known("w:13", Harness::Claude, None, None),
        ]))
    );
    assert_eq!(
        fixture.arguments(),
        words(&["--session", "main", "agent", "list"])
    );
}

#[test]
fn every_model_with_its_effort_is_read_back_from_the_name_it_was_started_under() {
    let started = Fixture::answering(AGENT_STARTED);
    let mut listed = Vec::new();
    let mut expected = Vec::new();
    for (index, (model, _head, _effort)) in every_model_with_its_effort().into_iter().enumerate() {
        agent_start(&started, Harness::Codex, model.clone(), "w1:p1", None)
            .emit()
            .expect("started");
        let name = started.arguments()[4].clone();
        listed.push(format!(
            r#"{{"name":"{name}","agent":"codex","agent_status":"idle","pane_id":"w:{index}"}}"#
        ));
        expected.push(Known {
            pane: pane(&format!("w:{index}")),
            harness: Harness::Codex,
            thread_name_option: None,
            model_option: Some(model),
        });
    }
    let fixture = Fixture::answering(&format!(
        r#"{{"id":"cli:agent:list","result":{{"type":"agent_list","agents":[{}]}}}}"#,
        listed.join(",")
    ));
    let emission = AgentList_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
    };
    assert_eq!(emission.emit(), Ok(Listing_Data::Listed(expected)));
}

#[test]
fn a_thread_name_is_read_back_as_the_datom_it_was_given_to_herdr_as() {
    let given = Fixture::answering(WORKSPACE_CREATED);
    workspace_create(&given).emit().expect("created");
    let label = given.arguments()[7].clone();
    let fixture = Fixture::answering(&format!(
        r#"{{"id":"cli:agent:list","result":{{"type":"agent_list","agents":[{{"name":"claude-haiku-high-w1-p1","agent":"claude","agent_status":"idle","pane_id":"w:1","display_agent":"{label}"}}]}}}}"#
    ));
    let emission = AgentList_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
    };
    assert_eq!(
        emission.emit(),
        Ok(Listing_Data::Listed(vec![Known {
            pane: pane("w:1"),
            harness: Harness::Claude,
            thread_name_option: Some(thread_name()),
            model_option: Some(haiku()),
        }]))
    );
}

#[test]
fn a_refusal_is_herdrs_exit_status() {
    let fixture = Fixture::new(
        r#"printf '%s\n' '{"id":"cli:pane:close","error":{"code":"pane_not_found","message":"no pane"}}' >&2
exit 7"#,
    );
    assert_eq!(
        PaneClose_Data {
            herdr: fixture.herdr(),
            pane: pane("w:p"),
        }
        .emit(),
        Ok(Closing_Data::Unclosed(7))
    );
    assert_eq!(
        workspace_create(&fixture).emit(),
        Ok(Creating_Data::Uncreated(7))
    );
    assert_eq!(
        AgentList_Data {
            herdr: fixture.herdr(),
            session: Session("main".into()),
        }
        .emit(),
        Ok(Listing_Data::Unlisted(7))
    );
}

#[test]
fn a_reply_that_cannot_be_read_is_no_outcome_the_call_may_have_been_made() {
    for reply in [
        "not json",
        "",
        r#"{"id":"x","result":{"type":"pane_list","panes":[]}}"#,
        r#"{"id":"x","result":{"type":"workspace_created"}}"#,
    ] {
        let fixture = Fixture::new(&format!("printf '%s' '{reply}'"));
        assert_eq!(
            workspace_create(&fixture).emit(),
            Err(Unobserved::Unanswered),
            "{reply}"
        );
        let listing = AgentList_Data {
            herdr: fixture.herdr(),
            session: Session("main".into()),
        };
        assert_eq!(listing.emit(), Err(Unobserved::Unanswered), "{reply}");
    }
}

#[test]
fn a_herdr_that_cannot_be_run_is_no_outcome_nothing_was_done() {
    let missing = Herdr {
        program: Program("/nonexistent/herdr".into()),
        milliseconds: Milliseconds(60_000),
    };
    let closing = PaneClose_Data {
        herdr: missing.clone(),
        pane: pane("w:p"),
    };
    assert_eq!(
        closing.emit(),
        Err(Unobserved::Rejected(Rejection::Unadmitted))
    );
    let listing = AgentList_Data {
        herdr: missing,
        session: Session("main".into()),
    };
    assert_eq!(
        listing.emit(),
        Err(Unobserved::Rejected(Rejection::Unadmitted))
    );
}

#[test]
fn a_herdr_a_signal_ends_is_no_outcome_the_call_may_have_been_made() {
    let fixture = Fixture::new("kill -9 $$");
    let closing = PaneClose_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
    };
    assert_eq!(closing.emit(), Err(Unobserved::Unanswered));
}

#[test]
fn a_call_that_outlasts_its_milliseconds_is_stopped_and_unanswered() {
    let fixture = Fixture::new("sleep 30");
    let started = std::time::Instant::now();
    let closing = PaneClose_Data {
        herdr: fixture.herdr_within(300),
        pane: pane("w:p"),
    };
    assert_eq!(closing.emit(), Err(Unobserved::Unanswered));
    let creating = WorkspaceCreate_Data {
        herdr: fixture.herdr_within(300),
        ..workspace_create(&fixture)
    };
    assert_eq!(creating.emit(), Err(Unobserved::Unanswered));
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

#[test]
fn a_call_within_its_milliseconds_is_answered() {
    let fixture =
        Fixture::new("sleep 0.2\nprintf '%s' '{\"id\":\"x\",\"result\":{\"type\":\"ok\"}}'");
    let closing = PaneClose_Data {
        herdr: fixture.herdr_within(20_000),
        pane: pane("w:p"),
    };
    assert_eq!(closing.emit(), Ok(Closing_Data::Closed));
}

#[test]
fn the_emission_enum_dispatches_each_emission_to_its_own_outcome() {
    let fixture = Fixture::answering(WORKSPACE_CREATED);
    assert_eq!(
        Emission::WorkspaceCreate(workspace_create(&fixture)).emit(),
        Ok(Outcome::Creating(Creating_Data::Created(pane("w:p"))))
    );
    let fixture = Fixture::answering(r#"{"id":"cli:pane:close","result":{"type":"ok"}}"#);
    assert_eq!(
        Emission::PaneClose(PaneClose_Data {
            herdr: fixture.herdr(),
            pane: pane("w:p"),
        })
        .emit(),
        Ok(Outcome::Closing(Closing_Data::Closed))
    );
}
