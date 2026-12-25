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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LockId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LockName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for LockName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FlowId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FlowId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LockPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for LockPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LockReason(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for LockReason {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LockRequest {
    pub lock_name: LockName,
    pub flow_id: FlowId,
    pub lock_path_vector: alloc::vec::Vec<LockPath>,
    pub lock_reason: LockReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Lock {
    pub lock_id: LockId,
    pub lock_name: LockName,
    pub flow_id: FlowId,
    pub lock_path_vector: alloc::vec::Vec<LockPath>,
    pub lock_reason: LockReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Give_Data {
    pub lock_id: LockId,
    pub flow_id: FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Lock(LockRequest),
    Give(Give_Data),
    Release(LockId),
    ReleaseAll(FlowId),
    Observe,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Locked(Lock),
    Given(Lock),
    Released(Lock),
    ReleasedAll(alloc::vec::Vec<Lock>),
    Observed(alloc::vec::Vec<Lock>),
    Overlapped(Lock),
    Faulty(LockPath),
    Unknown(LockId),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn lock(&self, lock_request: &LockRequest) -> core::result::Result<Lock, Output>;
    fn give(&self, give: &Give_Data) -> core::result::Result<Lock, Output>;
    fn release(&self, lock_id: &LockId) -> core::result::Result<Lock, Output>;
    fn release_all(
        &self,
        flow_id: &FlowId,
    ) -> core::result::Result<alloc::vec::Vec<Lock>, Output>;
    fn observe(&self) -> core::result::Result<alloc::vec::Vec<Lock>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Lock(carried) => {
                nexus.lock(carried).map_or_else(|refusal| refusal, Output::Locked)
            }
            Input::Give(carried) => {
                nexus.give(carried).map_or_else(|refusal| refusal, Output::Given)
            }
            Input::Release(carried) => {
                nexus.release(carried).map_or_else(|refusal| refusal, Output::Released)
            }
            Input::ReleaseAll(carried) => {
                nexus
                    .release_all(carried)
                    .map_or_else(|refusal| refusal, Output::ReleasedAll)
            }
            Input::Observe => {
                nexus.observe().map_or_else(|refusal| refusal, Output::Observed)
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(5180526225657965206i64),
    &[],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
