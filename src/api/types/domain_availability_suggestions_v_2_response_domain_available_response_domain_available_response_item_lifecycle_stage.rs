pub use crate::prelude::*;

/// Where an UNAVAILABLE domain is in its lifecycle. Absent when availability is AVAILABLE or UNKNOWN. `expired`, `redemption` and `pending_delete` are reported only with `source=whois`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage
{
    Registered,
    Expired,
    Redemption,
    PendingDelete,
    Restricted,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Registered => serializer.serialize_str("registered"),
            Self::Expired => serializer.serialize_str("expired"),
            Self::Redemption => serializer.serialize_str("redemption"),
            Self::PendingDelete => serializer.serialize_str("pending_delete"),
            Self::Restricted => serializer.serialize_str("restricted"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "registered" => Ok(Self::Registered),
            "expired" => Ok(Self::Expired),
            "redemption" => Ok(Self::Redemption),
            "pending_delete" => Ok(Self::PendingDelete),
            "restricted" => Ok(Self::Restricted),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registered => write!(f, "registered"),
            Self::Expired => write!(f, "expired"),
            Self::Redemption => write!(f, "redemption"),
            Self::PendingDelete => write!(f, "pending_delete"),
            Self::Restricted => write!(f, "restricted"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
