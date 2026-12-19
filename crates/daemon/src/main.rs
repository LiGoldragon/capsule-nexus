use capsule_nexus_daemon::{
    AcceptedPublic, Capsule, MetaConnection, PublicConnection, TranslatorLane,
};
use capsule_nexus_wire::configuration::ConfigurationFile;
use nexus_serving::{
    BootstrapReading, ConnectionServing, Listeners, Listening, MetaServing, NexusBootstrap,
};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let place = {
        let mut input = std::io::stdin().lock();
        let bootstrap = NexusBootstrap::read_bootstrap(&mut input)?;
        drop(input);
        nix::unistd::close(0)?;
        bootstrap
    };
    let admission = capsule_nexus_wire::ValidAdmission::try_from(&place.admission)
        .map_err(|message| format!("invalid Nexus bootstrap admission: {message}"))?;
    shared_translator::placement::validate_place_name(&place.place.place_name.0)?;
    shared_translator::placement::Preparable::prepare_for_start(&place.place)
        .map_err(|error| format!("place preparation failed: {error}"))?;
    // The Nexus does not start without its configuration: the file in its
    // place's state directory, which nothing else is read in place of.
    let configuration_file =
        ConfigurationFile::in_state(&shared_translator::placement::state_path(&place.place));
    let configuration = configuration_file
        .read()
        .map_err(|error| format!("Capsule Nexus has no configuration: {error}"))?;
    let listeners = Listeners::<capsule_nexus_wire::CapsuleNexus>::bind(
        &place.place,
        admission,
        place.peer_identity,
    )?;
    let capsule = Capsule::new(
        configuration,
        configuration_file,
        TranslatorLane::new(listeners.paths(), admission),
        admission,
    );
    // Both sockets' connections run on this runtime; the accepting stays on
    // threads of its own.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listeners = Arc::new(listeners);

    let meta_listeners = Arc::clone(&listeners);
    let meta_capsule = Arc::new(capsule.clone());
    let meta_runtime = runtime.handle().clone();
    std::thread::spawn(move || loop {
        match meta_listeners.accept_meta() {
            Ok(stream) => {
                meta_runtime.spawn(MetaConnection::serve(
                    stream,
                    Arc::clone(&meta_capsule),
                    meta_listeners.admission(),
                ));
            }
            Err(error) => {
                eprintln!("Capsule Nexus meta listener failed permanently: {error}");
                std::process::exit(1);
            }
        }
    });

    // The configuration is read: the public socket opens, which its accepting
    // waits for.
    let public = listeners.stage_public()?;
    listeners.publish_public(public);
    let bounds = capsule.bounds();
    loop {
        let accepted: AcceptedPublic = match listeners.accept_public(&capsule) {
            Ok(accepted) => accepted,
            Err(error) => {
                return Err(
                    format!("Capsule Nexus public listener failed permanently: {error}").into(),
                );
            }
        };
        runtime.spawn(PublicConnection::serve(
            accepted.stream,
            (),
            capsule.clone(),
            Arc::clone(&bounds),
        ));
    }
}
