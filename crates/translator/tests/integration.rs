#![cfg(feature = "text")]
use shared_translator::{ByteViewable, Restorable, Signal, Signalizable};
use signal_capsule_nexus::{Input, Outcome, Output};
use translator_serving::{Budgeting, ValidTextBudget};

#[test]
fn public_query_text_binary_response_text_crosses_layers() {
    let mut budget = ValidTextBudget {
        nodes: 32,
        depth: 8,
    }
    .budget();
    let query = shared_translator::decode::<Input>("List.main", &mut budget).unwrap();
    let wire = query.signalize().unwrap();
    let restored = Signal::<Input>::from(wire.bytes().to_vec())
        .restore()
        .unwrap();
    assert_eq!(restored, query);
    let response = Output::Listed(Outcome::Listed(vec![]));
    assert_eq!(shared_translator::encode(&response), "Listed.Listed.[]");
}
