pub use crate::prelude::*;

/// AVAILABLE: the domain can be registered. UNAVAILABLE: it cannot. UNKNOWN: availability could not be determined.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability
{
    Available,
    Unavailable,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Available => serializer.serialize_str("AVAILABLE"),
            Self::Unavailable => serializer.serialize_str("UNAVAILABLE"),
            Self::Unknown => serializer.serialize_str("UNKNOWN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "AVAILABLE" => Ok(Self::Available),
            "UNAVAILABLE" => Ok(Self::Unavailable),
            "UNKNOWN" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Available => write!(f, "AVAILABLE"),
            Self::Unavailable => write!(f, "UNAVAILABLE"),
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
