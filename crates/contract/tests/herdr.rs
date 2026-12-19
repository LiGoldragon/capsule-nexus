//! The translator's side of the contract, against a stub herdr: a script that
//! records the arguments it was called with and answers as herdr does. Each
//! emission's exact argument line, each reply's reading, a refusal, an
//! unreadable reply, a herdr that cannot be run and one a signal ends: the
//! last three have no outcome.

use capsule::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, SendKeys_Data, Starting_Data, WorkspaceCreate_Data,
};
use capsule::signal::{
    Directory, Harness, Herdr, Key, Known, Label, Model, ModelId, Pane, PaneId, Session,
};
use harness::{Launch, SessionId};
use message::signal::Message;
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
        Herdr(self.executable.to_string_lossy().into_owned())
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

fn words(arguments: &[&str]) -> Vec<String> {
    arguments.iter().map(|word| (*word).to_owned()).collect()
}

const WORKSPACE_CREATED: &str = r#"{"id":"cli:workspace:create","result":{"type":"workspace_created","workspace":{},"tab":{},"root_pane":{"pane_id":"w:p","terminal_id":"t","workspace_id":"w","tab_id":"tab","focused":false,"agent_status":"unknown","revision":1}}}"#;

fn workspace_create(fixture: &Fixture) -> WorkspaceCreate_Data {
    WorkspaceCreate_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
        directory: Directory("/work".into()),
        label: Label("{ Test Capsule }".into()),
    }
}

#[test]
fn a_workspace_is_created_without_focus_and_its_root_pane_is_the_pane_created() {
    let fixture = Fixture::answering(WORKSPACE_CREATED);
    assert_eq!(
        workspace_create(&fixture).emit(),
        Creating_Data::Created(pane("w:p"))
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
            "{ Test Capsule }",
            "--no-focus"
        ])
    );
}

#[test]
fn a_pane_reports_its_label_as_the_agent_it_displays() {
    let fixture = Fixture::answering(r#"{"id":"cli:pane:report-metadata","result":{"type":"ok"}}"#);
    let emission = PaneReport_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
        label: Label("{ Test Capsule }".into()),
    };
    assert_eq!(emission.emit(), Reporting_Data::Reported);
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
            "{ Test Capsule }"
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

#[test]
fn an_agent_is_started_under_its_kind_its_model_and_its_pane_with_the_model_id() {
    let fixture = Fixture::answering(AGENT_STARTED);
    let emission = AgentStart_Data {
        model_id: ModelId("claude-haiku-5-5".into()),
        ..agent_start(&fixture, Harness::Claude, Model::Haiku, "w1:p1", None)
    };
    assert_eq!(emission.emit(), Starting_Data::Started);
    assert_eq!(
        fixture.arguments(),
        words(&[
            "--session",
            "main",
            "agent",
            "start",
            "claude-haiku-w1-p1",
            "--kind",
            "claude",
            "--pane",
            "w1:p1",
            "--",
            "--model",
            "claude-haiku-5-5"
        ])
    );
}

#[test]
fn an_agent_name_is_lowercase_with_dashes_and_cut_to_thirty_two_characters() {
    let fixture = Fixture::answering("true");
    let emission = agent_start(
        &fixture,
        Harness::Codex,
        Model::Sol,
        "W_1:Pane.Ünder-the-sea-and-then-some-more",
        None,
    );
    assert_eq!(emission.emit(), Starting_Data::Started);
    let arguments = fixture.arguments();
    let name = &arguments[4];
    assert_eq!(name, "codex-sol-w_1-pane--nder-the-sea");
    assert_eq!(name.chars().count(), 32);
    assert_eq!(arguments[6], "codex");
}

#[test]
fn every_model_is_in_the_agent_name_by_its_lowercase_word() {
    let fixture = Fixture::answering(AGENT_STARTED);
    for (model, word) in [
        (Model::Fable, "fable"),
        (Model::Opus, "opus"),
        (Model::Sonnet, "sonnet"),
        (Model::Haiku, "haiku"),
        (Model::Astra, "astra"),
        (Model::Sol, "sol"),
        (Model::Luna, "luna"),
        (Model::Terra, "terra"),
    ] {
        agent_start(&fixture, Harness::Claude, model, "w1:p1", None).emit();
        assert_eq!(
            fixture.arguments()[4],
            format!("claude-{word}-w1-p1"),
            "{word}"
        );
    }
}

#[test]
fn a_launch_goes_into_the_harnesss_own_command_line_after_the_model() {
    let fixture = Fixture::answering(AGENT_STARTED);
    let begin = || Some(Launch::Begin(SessionId("abc-1".into())));
    let resume = || Some(Launch::Resume(SessionId("abc-1".into())));
    let tail = |harness, launch| {
        agent_start(&fixture, harness, Model::Haiku, "w1:p1", launch).emit();
        fixture.arguments()[10..].to_vec()
    };
    assert_eq!(
        tail(Harness::Claude, begin()),
        words(&["--model", "the-model-id", "--session-id", "abc-1"])[..]
    );
    assert_eq!(
        tail(Harness::Claude, resume()),
        words(&["--model", "the-model-id", "--resume", "abc-1"])[..]
    );
    assert_eq!(
        tail(Harness::Claude, None),
        words(&["--model", "the-model-id"])[..]
    );
    assert_eq!(
        tail(Harness::Codex, resume()),
        words(&["--model", "the-model-id", "resume", "abc-1"])[..]
    );
    // Codex takes no id to begin: Begin writes nothing.
    assert_eq!(
        tail(Harness::Codex, begin()),
        words(&["--model", "the-model-id"])[..]
    );
    assert_eq!(
        tail(Harness::Codex, None),
        words(&["--model", "the-model-id"])[..]
    );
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
    assert_eq!(emission.emit(), Prompting_Data::Prompted);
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
    question.emit();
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
    assert_eq!(emission.emit(), Pressing_Data::Pressed);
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
    assert_eq!(emission.emit(), Closing_Data::Closed);
    assert_eq!(
        fixture.arguments(),
        words(&["--session", "main", "pane", "close", "w:p"])
    );
}

#[test]
fn a_listing_keeps_the_agents_that_run_a_harness_the_nexus_knows_and_reads_their_model() {
    let fixture = Fixture::answering(
        r#"{"id":"cli:agent:list","result":{"type":"agent_list","agents":[{"name":"claude-haiku-w1-p1","agent":"claude","agent_status":"idle","pane_id":"w:1","display_agent":"{ Design Capsule }","interactive_ready":true},{"name":"codex-sol-w1-p2","agent":"codex","agent_status":"working","pane_id":"w:2","display_agent":""},{"name":"pi-c","agent":"pi","agent_status":"idle","pane_id":"w:3","display_agent":"{ Other }"},{"name":"claude-d","agent":"claude","agent_status":"idle","pane_id":"w:4"},{"name":"none","agent":null,"agent_status":"unknown","pane_id":"w:5"},{"name":"claude-unknown-w1-p6","agent":"claude","agent_status":"idle","pane_id":"w:6"},{"name":"codex-haiku-w1-p7","agent":"claude","agent_status":"idle","pane_id":"w:7"},{"agent":"claude","agent_status":"idle","pane_id":"w:8"},{"name":"claude-haiku","agent":"claude","agent_status":"idle","pane_id":"w:9"}]}}"#,
    );
    let emission = AgentList_Data {
        herdr: fixture.herdr(),
        session: Session("main".into()),
    };
    let known = |identity, harness, label: Option<&str>, model| Known {
        pane: pane(identity),
        harness,
        label_option: label.map(|label| Label(label.into())),
        model_option: model,
    };
    assert_eq!(
        emission.emit(),
        Listing_Data::Listed(vec![
            known(
                "w:1",
                Harness::Claude,
                Some("{ Design Capsule }"),
                Some(Model::Haiku)
            ),
            known("w:2", Harness::Codex, None, Some(Model::Sol)),
            // Not the Capsule's shape: no model.
            known("w:4", Harness::Claude, None, None),
            known("w:6", Harness::Claude, None, None),
            known("w:7", Harness::Claude, None, None),
            known("w:8", Harness::Claude, None, None),
            known("w:9", Harness::Claude, None, None),
        ])
    );
    assert_eq!(
        fixture.arguments(),
        words(&["--session", "main", "agent", "list"])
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
        Closing_Data::Unclosed(7)
    );
    assert_eq!(
        workspace_create(&fixture).emit(),
        Creating_Data::Uncreated(7)
    );
    assert_eq!(
        AgentList_Data {
            herdr: fixture.herdr(),
            session: Session("main".into()),
        }
        .emit(),
        Listing_Data::Unlisted(7)
    );
}

/// What an emission that has no outcome ends with: its exchange ends
/// unanswered, and the reason names the Unobserved the Nexus is owed.
fn unobserved(emit: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let ended = std::panic::catch_unwind(emit).expect_err("no outcome");
    ended.downcast_ref::<String>().cloned().unwrap_or_default()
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
        let created = workspace_create(&fixture);
        assert!(
            unobserved(move || {
                created.emit();
            })
            .contains("Unanswered"),
            "{reply}"
        );
        let listing = AgentList_Data {
            herdr: fixture.herdr(),
            session: Session("main".into()),
        };
        assert!(
            unobserved(move || {
                listing.emit();
            })
            .contains("Unanswered"),
            "{reply}"
        );
    }
}

#[test]
fn a_herdr_that_cannot_be_run_is_no_outcome_nothing_was_done() {
    let missing = Herdr("/nonexistent/herdr".into());
    let closing = PaneClose_Data {
        herdr: missing.clone(),
        pane: pane("w:p"),
    };
    assert!(unobserved(move || {
        closing.emit();
    })
    .contains("Rejected(Unadmitted)"));
    let listing = AgentList_Data {
        herdr: missing,
        session: Session("main".into()),
    };
    assert!(unobserved(move || {
        listing.emit();
    })
    .contains("Rejected(Unadmitted)"));
}

#[test]
fn a_herdr_a_signal_ends_is_no_outcome_the_call_may_have_been_made() {
    let fixture = Fixture::new("kill -9 $$");
    let closing = PaneClose_Data {
        herdr: fixture.herdr(),
        pane: pane("w:p"),
    };
    assert!(unobserved(move || {
        closing.emit();
    })
    .contains("Unanswered"));
}

#[test]
fn the_emission_enum_dispatches_each_emission_to_its_own_outcome() {
    let fixture = Fixture::answering(WORKSPACE_CREATED);
    assert_eq!(
        Emission::WorkspaceCreate(workspace_create(&fixture)).emit(),
        Outcome::Creating(Creating_Data::Created(pane("w:p")))
    );
    let fixture = Fixture::answering(r#"{"id":"cli:pane:close","result":{"type":"ok"}}"#);
    assert_eq!(
        Emission::PaneClose(PaneClose_Data {
            herdr: fixture.herdr(),
            pane: pane("w:p"),
        })
        .emit(),
        Outcome::Closing(Closing_Data::Closed)
    );
}
