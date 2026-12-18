use capsule_nexus_translator::CapsuleTranslator;
use translator_serving::TranslatorRunning;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    CapsuleTranslator.run()
}
