pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum DomainAvailabilitySuggestionsV2Response {
    DomainAvailabilitySuggestionsV2ResponseAvailability(
        DomainAvailabilitySuggestionsV2ResponseAvailability,
    ),

    DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse(
        DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse,
    ),
}

impl DomainAvailabilitySuggestionsV2Response {
    pub fn is_domain_availability_suggestions_v2response_availability(&self) -> bool {
        matches!(
            self,
            Self::DomainAvailabilitySuggestionsV2ResponseAvailability(_)
        )
    }

    pub fn is_domain_availability_suggestions_v2response_domain_available_response(&self) -> bool {
        matches!(
            self,
            Self::DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse(_)
        )
    }

    pub fn as_domain_availability_suggestions_v2response_availability(
        &self,
    ) -> Option<&DomainAvailabilitySuggestionsV2ResponseAvailability> {
        match self {
            Self::DomainAvailabilitySuggestionsV2ResponseAvailability(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_domain_availability_suggestions_v2response_availability(
        self,
    ) -> Option<DomainAvailabilitySuggestionsV2ResponseAvailability> {
        match self {
            Self::DomainAvailabilitySuggestionsV2ResponseAvailability(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_domain_availability_suggestions_v2response_domain_available_response(
        &self,
    ) -> Option<&DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse> {
        match self {
            Self::DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse(value) => {
                Some(value)
            }
            _ => None,
        }
    }

    pub fn into_domain_availability_suggestions_v2response_domain_available_response(
        self,
    ) -> Option<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse> {
        match self {
            Self::DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse(value) => {
                Some(value)
            }
            _ => None,
        }
    }
}

impl fmt::Display for DomainAvailabilitySuggestionsV2Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DomainAvailabilitySuggestionsV2ResponseAvailability(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
