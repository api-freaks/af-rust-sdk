pub use crate::prelude::*;

/// Wrapper with one result per entry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2Response {
    /// Array of results, one per entry, in the same order as the request. Each has the same fields as the Email Checker API response.
    #[serde(rename = "emailResponse")]
    #[serde(default)]
    pub email_response: Vec<BulkEmailValidateV2ResponseEmailResponseItem>,
}

impl BulkEmailValidateV2Response {
    pub fn builder() -> BulkEmailValidateV2ResponseBuilder {
        <BulkEmailValidateV2ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseBuilder {
    email_response: Option<Vec<BulkEmailValidateV2ResponseEmailResponseItem>>,
}

impl BulkEmailValidateV2ResponseBuilder {
    pub fn email_response(
        mut self,
        value: Vec<BulkEmailValidateV2ResponseEmailResponseItem>,
    ) -> Self {
        self.email_response = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2Response`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email_response`](BulkEmailValidateV2ResponseBuilder::email_response)
    pub fn build(self) -> Result<BulkEmailValidateV2Response, BuildError> {
        Ok(BulkEmailValidateV2Response {
            email_response: self
                .email_response
                .ok_or_else(|| BuildError::missing_field("email_response"))?,
        })
    }
}
