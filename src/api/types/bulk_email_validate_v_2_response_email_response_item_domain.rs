pub use crate::prelude::*;

/// Domain of the email address, with its reputation flags.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2ResponseEmailResponseItemDomain {
    /// Domain part of the email address.
    #[serde(default)]
    pub name: String,
    /// Whether the domain resolves and is set up for mail.
    #[serde(rename = "validDomain")]
    #[serde(default)]
    pub valid_domain: bool,
    /// Whether the domain belongs to a known temporary or disposable email provider. Left out when no domain can be read from the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposable: Option<bool>,
    /// Whether the domain is listed in spam databases. Left out when no domain can be read from the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam: Option<bool>,
    /// Whether the domain is a free or consumer email provider. Left out when no domain can be read from the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<bool>,
    /// Whether the domain is an alias service, for example duck.com, SimpleLogin or addy.io, that forwards mail to a real, lasting inbox under a different address. An alias domain is not reported as `disposable`.
    #[serde(default)]
    pub alias: bool,
    /// Returned only when `alias` is `true`. `free`: anyone can create aliases at this service for free. `premium`: the service needs a paid plan for aliases, or offers both free and paid plans.
    #[serde(rename = "aliasType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias_type: Option<BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemDomain {
    pub fn builder() -> BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder {
        <BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder {
    name: Option<String>,
    valid_domain: Option<bool>,
    disposable: Option<bool>,
    spam: Option<bool>,
    free: Option<bool>,
    alias: Option<bool>,
    alias_type: Option<BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn valid_domain(mut self, value: bool) -> Self {
        self.valid_domain = Some(value);
        self
    }

    pub fn disposable(mut self, value: bool) -> Self {
        self.disposable = Some(value);
        self
    }

    pub fn spam(mut self, value: bool) -> Self {
        self.spam = Some(value);
        self
    }

    pub fn free(mut self, value: bool) -> Self {
        self.free = Some(value);
        self
    }

    pub fn alias(mut self, value: bool) -> Self {
        self.alias = Some(value);
        self
    }

    pub fn alias_type(
        mut self,
        value: BulkEmailValidateV2ResponseEmailResponseItemDomainAliasType,
    ) -> Self {
        self.alias_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2ResponseEmailResponseItemDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder::name)
    /// - [`valid_domain`](BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder::valid_domain)
    /// - [`alias`](BulkEmailValidateV2ResponseEmailResponseItemDomainBuilder::alias)
    pub fn build(self) -> Result<BulkEmailValidateV2ResponseEmailResponseItemDomain, BuildError> {
        Ok(BulkEmailValidateV2ResponseEmailResponseItemDomain {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            valid_domain: self
                .valid_domain
                .ok_or_else(|| BuildError::missing_field("valid_domain"))?,
            disposable: self.disposable,
            spam: self.spam,
            free: self.free,
            alias: self
                .alias
                .ok_or_else(|| BuildError::missing_field("alias"))?,
            alias_type: self.alias_type,
        })
    }
}
