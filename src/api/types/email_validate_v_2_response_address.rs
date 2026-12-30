pub use crate::prelude::*;

/// Geolocation and security data for the IP address. Returned only when an `ip` was sent. An invalid or reserved IP returns only `validIpAddress`, set to `false`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EmailValidateV2ResponseAddress {
    /// Whether the IP address was recognized by the geolocation provider. `false` for an invalid or reserved IP, which is still a 200 response.
    #[serde(rename = "validIpAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_ip_address: Option<bool>,
    /// Geolocation data for the IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<EmailValidateV2ResponseAddressLocation>,
    /// Threat and anonymity profile of the IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<EmailValidateV2ResponseAddressSecurity>,
}

impl EmailValidateV2ResponseAddress {
    pub fn builder() -> EmailValidateV2ResponseAddressBuilder {
        <EmailValidateV2ResponseAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailValidateV2ResponseAddressBuilder {
    valid_ip_address: Option<bool>,
    location: Option<EmailValidateV2ResponseAddressLocation>,
    security: Option<EmailValidateV2ResponseAddressSecurity>,
}

impl EmailValidateV2ResponseAddressBuilder {
    pub fn valid_ip_address(mut self, value: bool) -> Self {
        self.valid_ip_address = Some(value);
        self
    }

    pub fn location(mut self, value: EmailValidateV2ResponseAddressLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn security(mut self, value: EmailValidateV2ResponseAddressSecurity) -> Self {
        self.security = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmailValidateV2ResponseAddress`].
    pub fn build(self) -> Result<EmailValidateV2ResponseAddress, BuildError> {
        Ok(EmailValidateV2ResponseAddress {
            valid_ip_address: self.valid_ip_address,
            location: self.location,
            security: self.security,
        })
    }
}
