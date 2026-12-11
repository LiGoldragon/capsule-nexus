use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use translator_library::{Bounds, Callable, OutputLimit, Program, Returned, Timeout, Unreturned};

fn bounds(timeout: Duration, limit: i64) -> Bounds {
    Bounds {
        timeout: Timeout(i64::try_from(timeout.as_millis()).expect("test timeout")),
        output_limit: OutputLimit(limit),
    }
}

fn shell(script: &str, timeout: Duration, limit: i64) -> Result<Returned, Unreturned> {
    Program("/bin/sh".into()).call(&["-c".into(), script.into()], &bounds(timeout, limit))
}

#[test]
fn captures_both_streams_within_one_joint_limit() {
    let returned =
        shell("printf out; printf err >&2", Duration::from_secs(2), 6).expect("bounded capture");
    assert!(returned.status.success());
    assert_eq!(returned.stdout, b"out");
    assert_eq!(returned.stderr, b"err");
}

#[test]
fn rapid_child_exit_still_drains_stderr() {
    for _ in 0..64 {
        let returned = shell("printf refusal >&2; exit 7", Duration::from_secs(2), 64)
            .expect("rapid child capture");
        assert_eq!(returned.status.code(), Some(7));
        assert_eq!(returned.stderr, b"refusal");
    }
}

#[test]
fn crossing_joint_limit_kills_and_reaps_group() {
    let started = Instant::now();
    let result = shell(
        "printf 12345; printf 67890 >&2; sleep 30",
        Duration::from_secs(5),
        9,
    );
    assert!(matches!(result, Err(Unreturned::OutputLimit)));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn deadline_kills_group_with_background_child_holding_pipes() {
    let started = Instant::now();
    let result = shell("sleep 30 & wait", Duration::from_millis(50), 1024);
    assert!(matches!(result, Err(Unreturned::Deadline)));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn spawn_failure_is_typed() {
    let result = Program("/definitely/not/a/program".into())
        .call(&[], &bounds(Duration::from_secs(1), 1));
    assert!(matches!(result, Err(Unreturned::Spawn(_))));
}

#[test]
fn bounds_that_name_no_end_or_no_output_call_nothing() {
    for bounds in [
        Bounds { timeout: Timeout(0), output_limit: OutputLimit(1) },
        Bounds { timeout: Timeout(-1), output_limit: OutputLimit(1) },
        Bounds { timeout: Timeout(1000), output_limit: OutputLimit(0) },
    ] {
        let result = Program("/bin/sh".into()).call(&["-c".into(), "exit 0".into()], &bounds);
        assert!(matches!(result, Err(Unreturned::Bounds)));
    }
}

#[test]
fn termination_leaves_a_process_outside_the_owned_group_alive() {
    struct Sentinel(Child);
    impl Drop for Sentinel {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let mut command = Command::new("sleep");
    command.arg("30").process_group(0);
    let mut sentinel = Sentinel(command.spawn().expect("start outside sentinel"));
    let result = shell("sleep 30 & wait", Duration::from_millis(50), 1024);

    assert!(matches!(result, Err(Unreturned::Deadline)));
    assert!(sentinel.0.try_wait().expect("inspect sentinel").is_none());
}
