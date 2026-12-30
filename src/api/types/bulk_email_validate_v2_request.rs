pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2Request {
    /// Entries to check, from 1 to 100 per request. A null entry, or an entry with a missing or blank `email`, rejects the whole request with a 400.
    #[serde(rename = "emailData")]
    #[serde(default)]
    pub email_data: Vec<BulkEmailValidateV2RequestEmailDataItem>,
    /// Your API key
    #[serde(rename = "apiKey")]
    #[serde(skip)]
    #[serde(default)]
    pub api_key: String,
    /// Response format: json or xml. Any other value returns a 406.
    #[serde(skip)]
    pub format: Option<BulkEmailValidateV2RequestFormat>,
}

impl BulkEmailValidateV2Request {
    pub fn builder() -> BulkEmailValidateV2RequestBuilder {
        <BulkEmailValidateV2RequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2RequestBuilder {
    email_data: Option<Vec<BulkEmailValidateV2RequestEmailDataItem>>,
    api_key: Option<String>,
    format: Option<BulkEmailValidateV2RequestFormat>,
}

impl BulkEmailValidateV2RequestBuilder {
    pub fn email_data(mut self, value: Vec<BulkEmailValidateV2RequestEmailDataItem>) -> Self {
        self.email_data = Some(value);
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn format(mut self, value: BulkEmailValidateV2RequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2Request`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email_data`](BulkEmailValidateV2RequestBuilder::email_data)
    /// - [`api_key`](BulkEmailValidateV2RequestBuilder::api_key)
    pub fn build(self) -> Result<BulkEmailValidateV2Request, BuildError> {
        Ok(BulkEmailValidateV2Request {
            email_data: self
                .email_data
                .ok_or_else(|| BuildError::missing_field("email_data"))?,
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
            format: self.format,
        })
    }
}
