pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkDomainAvailabilityCheckV2Response {
    /// One result per distinct entry, in no guaranteed order.
    #[serde(default)]
    pub bulk_domain_availability_response:
        Vec<BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem>,
}

impl BulkDomainAvailabilityCheckV2Response {
    pub fn builder() -> BulkDomainAvailabilityCheckV2ResponseBuilder {
        <BulkDomainAvailabilityCheckV2ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkDomainAvailabilityCheckV2ResponseBuilder {
    bulk_domain_availability_response:
        Option<Vec<BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem>>,
}

impl BulkDomainAvailabilityCheckV2ResponseBuilder {
    pub fn bulk_domain_availability_response(
        mut self,
        value: Vec<BulkDomainAvailabilityCheckV2ResponseBulkDomainAvailabilityResponseItem>,
    ) -> Self {
        self.bulk_domain_availability_response = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkDomainAvailabilityCheckV2Response`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bulk_domain_availability_response`](BulkDomainAvailabilityCheckV2ResponseBuilder::bulk_domain_availability_response)
    pub fn build(self) -> Result<BulkDomainAvailabilityCheckV2Response, BuildError> {
        Ok(BulkDomainAvailabilityCheckV2Response {
            bulk_domain_availability_response: self
                .bulk_domain_availability_response
                .ok_or_else(|| BuildError::missing_field("bulk_domain_availability_response"))?,
        })
    }
}
