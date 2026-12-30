pub use crate::prelude::*;

/// One email entry in the bulk request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2RequestEmailDataItem {
    /// The email address to check. A malformed address is not an error: it returns a 200 with `validSyntax` set to `false`.
    #[serde(default)]
    pub email: String,
    /// Optional label for record tracking, returned with the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional IP address, IPv4 or IPv6, for geolocation and security data. Recommended: without it the risk score has no IP reputation in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
}

impl BulkEmailValidateV2RequestEmailDataItem {
    pub fn builder() -> BulkEmailValidateV2RequestEmailDataItemBuilder {
        <BulkEmailValidateV2RequestEmailDataItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2RequestEmailDataItemBuilder {
    email: Option<String>,
    name: Option<String>,
    ip: Option<String>,
}

impl BulkEmailValidateV2RequestEmailDataItemBuilder {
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

    /// Consumes the builder and constructs a [`BulkEmailValidateV2RequestEmailDataItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](BulkEmailValidateV2RequestEmailDataItemBuilder::email)
    pub fn build(self) -> Result<BulkEmailValidateV2RequestEmailDataItem, BuildError> {
        Ok(BulkEmailValidateV2RequestEmailDataItem {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            name: self.name,
            ip: self.ip,
        })
    }
}
