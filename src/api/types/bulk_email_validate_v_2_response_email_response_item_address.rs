pub use crate::prelude::*;

/// Geolocation and security data for the IP address. Returned only when an `ip` was sent. An invalid or reserved IP returns only `validIpAddress`, set to `false`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAddress {
    /// Whether the IP address was recognized by the geolocation provider. `false` for an invalid or reserved IP, which is still a 200 response.
    #[serde(rename = "validIpAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_ip_address: Option<bool>,
    /// Geolocation data for the IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<BulkEmailValidateV2ResponseEmailResponseItemAddressLocation>,
    /// Threat and anonymity profile of the IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAddress {
    pub fn builder() -> BulkEmailValidateV2ResponseEmailResponseItemAddressBuilder {
        <BulkEmailValidateV2ResponseEmailResponseItemAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAddressBuilder {
    valid_ip_address: Option<bool>,
    location: Option<BulkEmailValidateV2ResponseEmailResponseItemAddressLocation>,
    security: Option<BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAddressBuilder {
    pub fn valid_ip_address(mut self, value: bool) -> Self {
        self.valid_ip_address = Some(value);
        self
    }

    pub fn location(
        mut self,
        value: BulkEmailValidateV2ResponseEmailResponseItemAddressLocation,
    ) -> Self {
        self.location = Some(value);
        self
    }

    pub fn security(
        mut self,
        value: BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity,
    ) -> Self {
        self.security = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2ResponseEmailResponseItemAddress`].
    pub fn build(self) -> Result<BulkEmailValidateV2ResponseEmailResponseItemAddress, BuildError> {
        Ok(BulkEmailValidateV2ResponseEmailResponseItemAddress {
            valid_ip_address: self.valid_ip_address,
            location: self.location,
            security: self.security,
        })
    }
}
