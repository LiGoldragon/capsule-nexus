#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Configuration {
    pub herdr: super::signal::Herdr,
    pub latests: super::signal::Latests,
}
#[rustfmt::skip]
impl ::signal::Contracted for Configuration {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6479996135049352441i64),
        &[
            <super::signal::Herdr as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Latests as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
