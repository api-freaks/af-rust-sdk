pub use crate::prelude::*;

/// DNS records of the email domain. Left out when the domain publishes neither an MX nor an A record, and for a malformed address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2ResponseEmailResponseItemDns {
    /// Every mail host at the domain's lowest MX preference, not just one. Hostnames keep their trailing dot. `["."]` means the domain publishes a null MX and accepts no mail at all. Left out when the domain has no MX record: check `aRecord` in that case.
    #[serde(rename = "mxRecord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mx_record: Option<Vec<String>>,
    /// IPv4 addresses from the A records of the domain. Returned when the domain has no MX record but does resolve.
    #[serde(rename = "aRecord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a_record: Option<Vec<String>>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemDns {
    pub fn builder() -> BulkEmailValidateV2ResponseEmailResponseItemDnsBuilder {
        <BulkEmailValidateV2ResponseEmailResponseItemDnsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseEmailResponseItemDnsBuilder {
    mx_record: Option<Vec<String>>,
    a_record: Option<Vec<String>>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemDnsBuilder {
    pub fn mx_record(mut self, value: Vec<String>) -> Self {
        self.mx_record = Some(value);
        self
    }

    pub fn a_record(mut self, value: Vec<String>) -> Self {
        self.a_record = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2ResponseEmailResponseItemDns`].
    pub fn build(self) -> Result<BulkEmailValidateV2ResponseEmailResponseItemDns, BuildError> {
        Ok(BulkEmailValidateV2ResponseEmailResponseItemDns {
            mx_record: self.mx_record,
            a_record: self.a_record,
        })
    }
}
