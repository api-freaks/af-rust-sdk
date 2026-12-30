pub use crate::prelude::*;

/// Returned when `sug` is omitted or `true`: the suggested domains.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
// required fields kept strict for untagged-union matching (fix_rust_untagged_union_required.py)
pub struct DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse {
    pub domain_available_response: Vec<
        DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem,
    >,
}

impl DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse {
    pub fn builder() -> DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseBuilder {
        <DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseBuilder {
    domain_available_response: Option<Vec<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem>>,
}

impl DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseBuilder {
    pub fn domain_available_response(
        mut self,
        value: Vec<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem>,
    ) -> Self {
        self.domain_available_response = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain_available_response`](DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseBuilder::domain_available_response)
    pub fn build(
        self,
    ) -> Result<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse, BuildError> {
        Ok(
            DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponse {
                domain_available_response: self
                    .domain_available_response
                    .ok_or_else(|| BuildError::missing_field("domain_available_response"))?,
            },
        )
    }
}
