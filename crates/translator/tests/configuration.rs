#![cfg(feature = "text")]
//! The tool that writes the Nexus's configuration file: the archive it
//! writes is the one the Nexus reads.

use capsule::matrix::Configuration;
use capsule::signal::{Herdr, Latest, Milliseconds, ModelId, Program};
use capsule_nexus_wire::configuration::ConfigurationFile;
use std::process::Command;

/// One Latest for every Model, in the order of `capsule::EVERY_MODEL`.
const EVERY_LATEST: &str = "[ Fable.claude-fable-5-2 Opus.claude-opus-5-5 \
     Sonnet.claude-sonnet-5-5 Haiku.claude-haiku-5-5 Astra.gpt-6.3-astra \
     Sol.gpt-6.2-sol Luna.gpt-6-luna Terra.gpt-6.1-terra ]";

const EVERY_ID: [&str; 8] = [
    "claude-fable-5-2",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
    "gpt-6.3-astra",
    "gpt-6.2-sol",
    "gpt-6-luna",
    "gpt-6.1-terra",
];

fn tool(arguments: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_capsule-configuration"))
        .args(arguments)
        .output()
        .expect("run the tool")
}

fn directory(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "capsule-configuration-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("test directory");
    path
}

#[test]
fn the_file_it_writes_is_the_configuration_the_nexus_reads() {
    let directory = directory("written");
    let file = directory.join(capsule_nexus_wire::CONFIGURATION_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        &format!("{{ {{ /path/to/herdr 120000 }} {EVERY_LATEST} }}"),
    ]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        ConfigurationFile::at(&file).read().expect("the archive"),
        capsule::CompleteConfiguration::of(&Configuration {
            herdr: Herdr {
                program: Program("/path/to/herdr".into()),
                milliseconds: Milliseconds(120_000),
            },
            latest_vector: EVERY_ID
                .into_iter()
                .zip([
                    Latest::Fable,
                    Latest::Opus,
                    Latest::Sonnet,
                    Latest::Haiku,
                    Latest::Astra,
                    Latest::Sol,
                    Latest::Luna,
                    Latest::Terra,
                ])
                .map(|(id, latest)| latest(ModelId(id.into())))
                .collect(),
        })
        .expect("complete")
    );
    assert!(!directory
        .join(format!(
            "{}.next",
            capsule_nexus_wire::CONFIGURATION_FILE_NAME
        ))
        .exists());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn what_is_not_a_configuration_writes_nothing() {
    let directory = directory("refused");
    let file = directory.join(capsule_nexus_wire::CONFIGURATION_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        "{ { /path/to/herdr 120000 } [ Haiku ] }",
    ]);
    assert!(!output.status.success());
    let incomplete = tool(&[
        file.to_str().expect("path"),
        "{ { /path/to/herdr 120000 } [ Haiku.claude-haiku-5-5 ] }",
    ]);
    assert!(!incomplete.status.success());
    assert!(!file.exists());
    assert!(!tool(&[]).status.success());
    let _ = std::fs::remove_dir_all(directory);
}
