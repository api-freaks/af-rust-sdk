pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem {
    /// The registrable domain that was checked, in lowercase, which can differ from the text sent. Internationalised names are returned in Punycode.
    #[serde(default)]
    pub domain: String,
    /// AVAILABLE: the domain can be registered. UNAVAILABLE: it cannot. UNKNOWN: availability could not be determined.
    pub availability:
        BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemAvailability,
    /// Where an UNAVAILABLE domain is in its lifecycle. Absent when availability is AVAILABLE or UNKNOWN. `expired`, `redemption` and `pending_delete` are reported only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle_stage: Option<
        BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemLifecycleStage,
    >,
    /// Expiry date (YYYY-MM-DD) from the live WHOIS record, or the registry date when the registrar gives none. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    /// Status codes from the registrar and the registry together, in lowercase, for example clienttransferprohibited, redemptionperiod or pendingdelete. Left out when the record has none. Only with `source=whois`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_status: Option<Vec<String>>,
    /// Whether this domain was processed. false goes with availability UNKNOWN.
    #[serde(default)]
    pub status: bool,
    /// Why the domain could not be checked, or Restricted for a restricted domain. Left out otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem {
    pub fn builder(
    ) -> BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder {
        <BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder {
    domain: Option<String>,
    availability:
        Option<BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemAvailability>,
    lifecycle_stage: Option<
        BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemLifecycleStage,
    >,
    expiry_date: Option<NaiveDate>,
    domain_status: Option<Vec<String>>,
    status: Option<bool>,
    message: Option<String>,
}

impl BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder {
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn availability(
        mut self,
        value: BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemAvailability,
    ) -> Self {
        self.availability = Some(value);
        self
    }

    pub fn lifecycle_stage(
        mut self,
        value: BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemLifecycleStage,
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

    pub fn status(mut self, value: bool) -> Self {
        self.status = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder::domain)
    /// - [`availability`](BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder::availability)
    /// - [`status`](BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItemBuilder::status)
    pub fn build(
        self,
    ) -> Result<BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem, BuildError>
    {
        Ok(
            BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem {
                domain: self
                    .domain
                    .ok_or_else(|| BuildError::missing_field("domain"))?,
                availability: self
                    .availability
                    .ok_or_else(|| BuildError::missing_field("availability"))?,
                lifecycle_stage: self.lifecycle_stage,
                expiry_date: self.expiry_date,
                domain_status: self.domain_status,
                status: self
                    .status
                    .ok_or_else(|| BuildError::missing_field("status"))?,
                message: self.message,
            },
        )
    }
}
