pub use crate::prelude::*;

/// Returned only when `alias` is `true`. `free`: anyone can create aliases at this service for free. `premium`: the service needs a paid plan for aliases, or offers both free and paid plans.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType {
    Free,
    Premium,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Free => serializer.serialize_str("free"),
            Self::Premium => serializer.serialize_str("premium"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "free" => Ok(Self::Free),
            "premium" => Ok(Self::Premium),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Free => write!(f, "free"),
            Self::Premium => write!(f, "premium"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
