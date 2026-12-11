use capsule_nexus_translator::CapsuleTranslator;
use translator_library::TranslatorRunning;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    CapsuleTranslator.run()
}
