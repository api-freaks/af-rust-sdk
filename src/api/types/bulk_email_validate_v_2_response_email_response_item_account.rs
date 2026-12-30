pub use crate::prelude::*;

/// Mailbox-level signals. Left out for a malformed address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAccount {
    /// Whether the address is role-based, for example `admin@`, `support@`, `sales@`, `info@` or `contact@`.
    #[serde(default)]
    pub role: bool,
    /// Whether the mailbox is full. Returned only when the mail server response makes it clear.
    #[serde(rename = "fullMailBox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_mail_box: Option<bool>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAccount {
    pub fn builder() -> BulkEmailValidateV2ResponseEmailResponseItemAccountBuilder {
        <BulkEmailValidateV2ResponseEmailResponseItemAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAccountBuilder {
    role: Option<bool>,
    full_mail_box: Option<bool>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAccountBuilder {
    pub fn role(mut self, value: bool) -> Self {
        self.role = Some(value);
        self
    }

    pub fn full_mail_box(mut self, value: bool) -> Self {
        self.full_mail_box = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2ResponseEmailResponseItemAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`role`](BulkEmailValidateV2ResponseEmailResponseItemAccountBuilder::role)
    pub fn build(self) -> Result<BulkEmailValidateV2ResponseEmailResponseItemAccount, BuildError> {
        Ok(BulkEmailValidateV2ResponseEmailResponseItemAccount {
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            full_mail_box: self.full_mail_box,
        })
    }
}
