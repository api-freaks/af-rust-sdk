pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DomainAvailabilityCheckV2Response {
    /// The domain that was checked. Internationalised names are returned in Punycode.
    #[serde(default)]
    pub domain: String,
    /// AVAILABLE: the domain can be registered. UNAVAILABLE: it cannot. UNKNOWN: availability could not be determined.
    pub availability: DomainAvailabilityCheckV2ResponseAvailability,
    /// Where an UNAVAILABLE domain is in its lifecycle. Absent when availability is AVAILABLE or UNKNOWN. `expired`, `redemption` and `pending_delete` are reported only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle_stage: Option<DomainAvailabilityCheckV2ResponseLifecycleStage>,
    /// Expiry date (YYYY-MM-DD) from the live WHOIS record, or the registry date when the registrar gives none. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    /// Status codes from the registrar and the registry together, in lowercase, for example clienttransferprohibited, redemptionperiod or pendingdelete. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_status: Option<Vec<String>>,
    /// Restricted is returned when the registry WHOIS reports the name as reserved or blocked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl DomainAvailabilityCheckV2Response {
    pub fn builder() -> DomainAvailabilityCheckV2ResponseBuilder {
        <DomainAvailabilityCheckV2ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainAvailabilityCheckV2ResponseBuilder {
    domain: Option<String>,
    availability: Option<DomainAvailabilityCheckV2ResponseAvailability>,
    lifecycle_stage: Option<DomainAvailabilityCheckV2ResponseLifecycleStage>,
    expiry_date: Option<NaiveDate>,
    domain_status: Option<Vec<String>>,
    message: Option<String>,
}

impl DomainAvailabilityCheckV2ResponseBuilder {
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn availability(mut self, value: DomainAvailabilityCheckV2ResponseAvailability) -> Self {
        self.availability = Some(value);
        self
    }

    pub fn lifecycle_stage(
        mut self,
        value: DomainAvailabilityCheckV2ResponseLifecycleStage,
    ) -> Self {
        self.lifecycle_stage = Some(value);
        self
    }

    pub fn expiry_date(mut self, value: NaiveDate) -> Self {
        self.expiry_date = Some(value);
        self
    }

    pub fn domain_status(mut self, value: Vec<String>) -> Self {
        self.domain_status = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DomainAvailabilityCheckV2Response`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](DomainAvailabilityCheckV2ResponseBuilder::domain)
    /// - [`availability`](DomainAvailabilityCheckV2ResponseBuilder::availability)
    pub fn build(self) -> Result<DomainAvailabilityCheckV2Response, BuildError> {
        Ok(DomainAvailabilityCheckV2Response {
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            availability: self
                .availability
                .ok_or_else(|| BuildError::missing_field("availability"))?,
            lifecycle_stage: self.lifecycle_stage,
            expiry_date: self.expiry_date,
            domain_status: self.domain_status,
            message: self.message,
        })
    }
}
