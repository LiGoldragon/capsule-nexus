//! Writes the configuration file the Capsule Nexus starts from.
//!
//! `capsule-configuration <file> '<Configuration datom>'`, for example
//! `capsule-configuration ~/.local/state/nexus/main/capsule-configuration.signal
//! '{ { /path/to/herdr 60000 } [ { Fable.ExtraHigh claude-fable-5-2 } { Astra.Medium gpt-6.4-astra } ] }'`,
//! the herdr program and the milliseconds a call of it may take, and the
//! Latests it holds, each a Model and its id. The file is written whole,
//! beside itself and then renamed over it.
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
    file.write(&configuration)?;
    Ok(())
}
