//! Writes the configuration file the Capsule Nexus starts from.
//!
//! `capsule-configuration <file> '<Configuration datom>'`, for example
//! `capsule-configuration ~/.local/state/nexus/main/capsule-configuration.signal
//! '{ { /path/to/herdr 60000 } [ Fable.claude-fable-5-2 … Terra.gpt-6.1-terra ] }'`,
//! the herdr program and the milliseconds a call of it may take, and one
//! Latest for every Model. The file is written whole, beside itself and
//! then renamed over it.
use capsule::matrix::Configuration;
use capsule_nexus_wire::configuration::ConfigurationFile;
use translator_serving::{Budgeting, ValidTextBudget};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(file), Some(text), None) = (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err("usage: capsule-configuration <file> '<Configuration datom>'".into());
    };
    let configuration =
        shared_translator::decode::<Configuration>(&text, &mut ValidTextBudget::MAXIMUM.budget())
            .map_err(|error| format!("not a Configuration: {error:?}"))?;
    let file = ConfigurationFile::at(file);
    file.write(&file.complete(&configuration)?)?;
    Ok(())
}
