use capsule_nexus_translator::CapsuleTranslator;
use translator_serving::{TranslatorError, TranslatorRunning};

fn main() -> Result<(), TranslatorError> {
    match TranslatorRunning::run(CapsuleTranslator)? {}
}
