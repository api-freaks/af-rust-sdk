pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkDomainAvailabilityCheckV2Request {
    /// List of domain names to check. Maximum 100 domains per request.
    #[serde(rename = "domainNames")]
    #[serde(default)]
    pub domain_names: Vec<String>,
    /// Your API key
    #[serde(rename = "apiKey")]
    #[serde(skip)]
    #[serde(default)]
    pub api_key: String,
    /// Format of the response: json or xml.
    #[serde(skip)]
    pub format: Option<BulkDomainAvailabilityCheckV2RequestFormat>,
    /// Data source: dns (default) or whois. whois can also return expiry_date and domain_status, and the two sources can disagree on availability itself: a name dns reports as AVAILABLE can be UNAVAILABLE in whois.
    #[serde(skip)]
    pub source: Option<BulkDomainAvailabilityCheckV2RequestSource>,
}

impl BulkDomainAvailabilityCheckV2Request {
    pub fn builder() -> BulkDomainAvailabilityCheckV2RequestBuilder {
        <BulkDomainAvailabilityCheckV2RequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkDomainAvailabilityCheckV2RequestBuilder {
    domain_names: Option<Vec<String>>,
    api_key: Option<String>,
    format: Option<BulkDomainAvailabilityCheckV2RequestFormat>,
    source: Option<BulkDomainAvailabilityCheckV2RequestSource>,
}

impl BulkDomainAvailabilityCheckV2RequestBuilder {
    pub fn domain_names(mut self, value: Vec<String>) -> Self {
        self.domain_names = Some(value);
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn format(mut self, value: BulkDomainAvailabilityCheckV2RequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn source(mut self, value: BulkDomainAvailabilityCheckV2RequestSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkDomainAvailabilityCheckV2Request`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain_names`](BulkDomainAvailabilityCheckV2RequestBuilder::domain_names)
    /// - [`api_key`](BulkDomainAvailabilityCheckV2RequestBuilder::api_key)
    pub fn build(self) -> Result<BulkDomainAvailabilityCheckV2Request, BuildError> {
        Ok(BulkDomainAvailabilityCheckV2Request {
            domain_names: self
                .domain_names
                .ok_or_else(|| BuildError::missing_field("domain_names"))?,
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
            format: self.format,
            source: self.source,
        })
    }
}
