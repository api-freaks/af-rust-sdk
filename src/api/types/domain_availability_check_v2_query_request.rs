pub use crate::prelude::*;

/// Query parameters for domain_availability_check_v2
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DomainAvailabilityCheckV2QueryRequest {
    /// Your API key
    #[serde(rename = "apiKey")]
    #[serde(default)]
    pub api_key: String,
    /// Format of the response: json or xml.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<DomainAvailabilityCheckV2RequestFormat>,
    /// Domain name to check. Uppercase letters and surrounding spaces are accepted. A full URL or subdomain is reduced to the registrable domain, and internationalised names are returned in Punycode.
    #[serde(default)]
    pub domain: String,
    /// Data source: dns (default) or whois. The value must be lowercase. whois can also return expiry_date and domain_status, and the two sources can disagree on availability itself: a name dns reports as AVAILABLE can be UNAVAILABLE in whois.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<DomainAvailabilityCheckV2RequestSource>,
}

impl DomainAvailabilityCheckV2QueryRequest {
    pub fn builder() -> DomainAvailabilityCheckV2QueryRequestBuilder {
        <DomainAvailabilityCheckV2QueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainAvailabilityCheckV2QueryRequestBuilder {
    api_key: Option<String>,
    format: Option<DomainAvailabilityCheckV2RequestFormat>,
    domain: Option<String>,
    source: Option<DomainAvailabilityCheckV2RequestSource>,
}

impl DomainAvailabilityCheckV2QueryRequestBuilder {
    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn format(mut self, value: DomainAvailabilityCheckV2RequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn source(mut self, value: DomainAvailabilityCheckV2RequestSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DomainAvailabilityCheckV2QueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key`](DomainAvailabilityCheckV2QueryRequestBuilder::api_key)
    /// - [`domain`](DomainAvailabilityCheckV2QueryRequestBuilder::domain)
    pub fn build(self) -> Result<DomainAvailabilityCheckV2QueryRequest, BuildError> {
        Ok(DomainAvailabilityCheckV2QueryRequest {
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
            format: self.format,
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            source: self.source,
        })
    }
}
