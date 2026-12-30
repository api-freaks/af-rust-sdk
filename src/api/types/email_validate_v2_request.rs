pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EmailValidateV2Request {
    /// The email address to check. A malformed address is not an error: it returns a 200 with `validSyntax` set to `false`.
    #[serde(default)]
    pub email: String,
    /// Optional label for record tracking, returned with the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional IP address, IPv4 or IPv6, for geolocation and security data. Recommended: without it the risk score has no IP reputation in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Your API key
    #[serde(rename = "apiKey")]
    #[serde(skip)]
    #[serde(default)]
    pub api_key: String,
    /// Response format: json or xml. Any other value returns a 406.
    #[serde(skip)]
    pub format: Option<EmailValidateV2RequestFormat>,
}

impl EmailValidateV2Request {
    pub fn builder() -> EmailValidateV2RequestBuilder {
        <EmailValidateV2RequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailValidateV2RequestBuilder {
    email: Option<String>,
    name: Option<String>,
    ip: Option<String>,
    api_key: Option<String>,
    format: Option<EmailValidateV2RequestFormat>,
}

impl EmailValidateV2RequestBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn ip(mut self, value: impl Into<String>) -> Self {
        self.ip = Some(value.into());
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn format(mut self, value: EmailValidateV2RequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmailValidateV2Request`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](EmailValidateV2RequestBuilder::email)
    /// - [`api_key`](EmailValidateV2RequestBuilder::api_key)
    pub fn build(self) -> Result<EmailValidateV2Request, BuildError> {
        Ok(EmailValidateV2Request {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            name: self.name,
            ip: self.ip,
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
            format: self.format,
        })
    }
}
