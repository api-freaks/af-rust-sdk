pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem {
    /// The domain that was checked. Internationalised names are returned in Punycode.
    #[serde(default)]
    pub domain: String,
    /// AVAILABLE: the domain can be registered. UNAVAILABLE: it cannot. UNKNOWN: availability could not be determined.
    pub availability: DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability,
    /// Where an UNAVAILABLE domain is in its lifecycle. Absent when availability is AVAILABLE or UNKNOWN. `expired`, `redemption` and `pending_delete` are reported only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle_stage: Option<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage>,
    /// Expiry date (YYYY-MM-DD) from the live WHOIS record, or the registry date when the registrar gives none. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    /// Status codes from the registrar and the registry together, in lowercase, for example clienttransferprohibited, redemptionperiod or pendingdelete. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_status: Option<Vec<String>>,
    /// `Restricted` is returned when the registry WHOIS reports the name as reserved or blocked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem {
    pub fn builder() -> DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder{
        <DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder {
    domain: Option<String>,
    availability: Option<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability>,
    lifecycle_stage: Option<DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage>,
    expiry_date: Option<NaiveDate>,
    domain_status: Option<Vec<String>>,
    message: Option<String>,
}

impl
    DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder
{
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn availability(
        mut self,
        value: DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemAvailability,
    ) -> Self {
        self.availability = Some(value);
        self
    }

    pub fn lifecycle_stage(
        mut self,
        value: DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemLifecycleStage,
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

    /// Consumes the builder and constructs a [`DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder::domain)
    /// - [`availability`](DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItemBuilder::availability)
    pub fn build(
        self,
    ) -> Result<
        DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem,
        BuildError,
    > {
        Ok(DomainAvailabilitySuggestionsV2ResponseDomainAvailableResponseDomainAvailableResponseItem {
            domain: self.domain.ok_or_else(|| BuildError::missing_field("domain"))?,
            availability: self.availability.ok_or_else(|| BuildError::missing_field("availability"))?,
            lifecycle_stage: self.lifecycle_stage,
            expiry_date: self.expiry_date,
            domain_status: self.domain_status,
            message: self.message,
        })
    }
}
