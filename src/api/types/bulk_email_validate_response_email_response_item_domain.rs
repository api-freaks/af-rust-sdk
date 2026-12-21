pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateResponseEmailResponseItemDomain {
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<bool>,
    #[serde(rename = "catchAll")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catch_all: Option<bool>,
    #[serde(rename = "validDomain")]
    #[serde(default)]
    pub valid_domain: bool,
}

impl BulkEmailValidateResponseEmailResponseItemDomain {
    pub fn builder() -> BulkEmailValidateResponseEmailResponseItemDomainBuilder {
        <BulkEmailValidateResponseEmailResponseItemDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateResponseEmailResponseItemDomainBuilder {
    name: Option<String>,
    disposable: Option<bool>,
    spam: Option<bool>,
    free: Option<bool>,
    catch_all: Option<bool>,
    valid_domain: Option<bool>,
}

impl BulkEmailValidateResponseEmailResponseItemDomainBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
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

    pub fn catch_all(mut self, value: bool) -> Self {
        self.catch_all = Some(value);
        self
    }

    pub fn valid_domain(mut self, value: bool) -> Self {
        self.valid_domain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateResponseEmailResponseItemDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](BulkEmailValidateResponseEmailResponseItemDomainBuilder::name)
    /// - [`valid_domain`](BulkEmailValidateResponseEmailResponseItemDomainBuilder::valid_domain)
    pub fn build(self) -> Result<BulkEmailValidateResponseEmailResponseItemDomain, BuildError> {
        Ok(BulkEmailValidateResponseEmailResponseItemDomain {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            disposable: self.disposable,
            spam: self.spam,
            free: self.free,
            catch_all: self.catch_all,
            valid_domain: self
                .valid_domain
                .ok_or_else(|| BuildError::missing_field("valid_domain"))?,
        })
    }
}
