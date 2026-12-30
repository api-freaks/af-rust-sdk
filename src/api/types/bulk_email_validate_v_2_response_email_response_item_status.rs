pub use crate::prelude::*;

/// Deliverability assessment, always one of five values. `valid`: the mail server accepted the mailbox. `accept_all`: the server accepted the address, but the domain accepts every address, so the mailbox itself is unconfirmed. `invalid`: the address cannot receive mail. `risky`: the mailbox exists but delivery is likely to fail. `unknown`: no definite answer could be obtained, for example when the server asked to try again later or would not talk to the verifier.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BulkEmailValidateV2ResponseEmailResponseItemStatus {
    Valid,
    AcceptAll,
    Invalid,
    Risky,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BulkEmailValidateV2ResponseEmailResponseItemStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Valid => serializer.serialize_str("valid"),
            Self::AcceptAll => serializer.serialize_str("accept_all"),
            Self::Invalid => serializer.serialize_str("invalid"),
            Self::Risky => serializer.serialize_str("risky"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BulkEmailValidateV2ResponseEmailResponseItemStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "valid" => Ok(Self::Valid),
            "accept_all" => Ok(Self::AcceptAll),
            "invalid" => Ok(Self::Invalid),
            "risky" => Ok(Self::Risky),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BulkEmailValidateV2ResponseEmailResponseItemStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Valid => write!(f, "valid"),
            Self::AcceptAll => write!(f, "accept_all"),
            Self::Invalid => write!(f, "invalid"),
            Self::Risky => write!(f, "risky"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
