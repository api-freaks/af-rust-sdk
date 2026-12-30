pub use crate::prelude::*;

/// Query parameters for domain_availability_suggestions_v2
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DomainAvailabilitySuggestionsV2QueryRequest {
    /// Your API key
    #[serde(rename = "apiKey")]
    #[serde(default)]
    pub api_key: String,
    /// Format of the response: json or xml.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<DomainAvailabilitySuggestionsV2RequestFormat>,
    /// Domain name to check and build suggestions from. Uppercase letters and surrounding spaces are accepted. A full URL or subdomain is reduced to the registrable domain, and internationalised names are returned in Punycode.
    #[serde(default)]
    pub domain: String,
    /// Data source: dns (default) or whois. The value must be lowercase. whois can also return expiry_date and domain_status, and the two sources can disagree on availability itself: a name dns reports as AVAILABLE can be UNAVAILABLE in whois.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<DomainAvailabilitySuggestionsV2RequestSource>,
    /// Omit it, or send true, to get an array of suggested domains. Any other value (false, 0, an empty string) returns a single result for exactly the given domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sug: Option<bool>,
    /// Number of suggestions, a whole number from 1 to 100. At least 5 are returned for lower values. 0, negative, decimal or non-numeric values and values over 100 return 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

impl DomainAvailabilitySuggestionsV2QueryRequest {
    pub fn builder() -> DomainAvailabilitySuggestionsV2QueryRequestBuilder {
        <DomainAvailabilitySuggestionsV2QueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainAvailabilitySuggestionsV2QueryRequestBuilder {
    api_key: Option<String>,
    format: Option<DomainAvailabilitySuggestionsV2RequestFormat>,
    domain: Option<String>,
    source: Option<DomainAvailabilitySuggestionsV2RequestSource>,
    sug: Option<bool>,
    count: Option<i64>,
}

impl DomainAvailabilitySuggestionsV2QueryRequestBuilder {
    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn format(mut self, value: DomainAvailabilitySuggestionsV2RequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn source(mut self, value: DomainAvailabilitySuggestionsV2RequestSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn sug(mut self, value: bool) -> Self {
        self.sug = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DomainAvailabilitySuggestionsV2QueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key`](DomainAvailabilitySuggestionsV2QueryRequestBuilder::api_key)
    /// - [`domain`](DomainAvailabilitySuggestionsV2QueryRequestBuilder::domain)
    pub fn build(self) -> Result<DomainAvailabilitySuggestionsV2QueryRequest, BuildError> {
        Ok(DomainAvailabilitySuggestionsV2QueryRequest {
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
            format: self.format,
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            source: self.source,
            sug: self.sug,
            count: self.count,
        })
    }
}
