pub use crate::prelude::*;

/// Threat and anonymity profile of the IP address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity {
    /// Risk score of the IP address. Higher values mean higher security risk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threat_score: Option<i64>,
    /// Whether the IP address is routed through the Tor network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_tor: Option<bool>,
    /// Whether the IP address operates as a proxy server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_proxy: Option<bool>,
    /// Type of proxy, for example `VPN`, `HTTP` or `SOCKS`. Included only when `is_proxy` is `true`, and not for every proxy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_type: Option<String>,
    /// Service operating the proxy. Included only when `is_proxy` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_provider: Option<String>,
    /// Whether the IP address hides the identity of its user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_anonymous: Option<bool>,
    /// Whether the IP address is a confirmed malicious source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_known_attacker: Option<bool>,
    /// Whether the IP address is associated with sending spam.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_spam: Option<bool>,
    /// Whether the IP address belongs to a bot network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_bot: Option<bool>,
    /// Whether the IP address belongs to a cloud provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cloud_provider: Option<bool>,
    /// Name of the cloud or hosting provider. An empty string when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider: Option<String>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity {
    pub fn builder() -> BulkEmailValidateV2ResponseEmailResponseItemAddressSecurityBuilder {
        <BulkEmailValidateV2ResponseEmailResponseItemAddressSecurityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkEmailValidateV2ResponseEmailResponseItemAddressSecurityBuilder {
    threat_score: Option<i64>,
    is_tor: Option<bool>,
    is_proxy: Option<bool>,
    proxy_type: Option<String>,
    proxy_provider: Option<String>,
    is_anonymous: Option<bool>,
    is_known_attacker: Option<bool>,
    is_spam: Option<bool>,
    is_bot: Option<bool>,
    is_cloud_provider: Option<bool>,
    cloud_provider: Option<String>,
}

impl BulkEmailValidateV2ResponseEmailResponseItemAddressSecurityBuilder {
    pub fn threat_score(mut self, value: i64) -> Self {
        self.threat_score = Some(value);
        self
    }

    pub fn is_tor(mut self, value: bool) -> Self {
        self.is_tor = Some(value);
        self
    }

    pub fn is_proxy(mut self, value: bool) -> Self {
        self.is_proxy = Some(value);
        self
    }

    pub fn proxy_type(mut self, value: impl Into<String>) -> Self {
        self.proxy_type = Some(value.into());
        self
    }

    pub fn proxy_provider(mut self, value: impl Into<String>) -> Self {
        self.proxy_provider = Some(value.into());
        self
    }

    pub fn is_anonymous(mut self, value: bool) -> Self {
        self.is_anonymous = Some(value);
        self
    }

    pub fn is_known_attacker(mut self, value: bool) -> Self {
        self.is_known_attacker = Some(value);
        self
    }

    pub fn is_spam(mut self, value: bool) -> Self {
        self.is_spam = Some(value);
        self
    }

    pub fn is_bot(mut self, value: bool) -> Self {
        self.is_bot = Some(value);
        self
    }

    pub fn is_cloud_provider(mut self, value: bool) -> Self {
        self.is_cloud_provider = Some(value);
        self
    }

    pub fn cloud_provider(mut self, value: impl Into<String>) -> Self {
        self.cloud_provider = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity`].
    pub fn build(
        self,
    ) -> Result<BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity, BuildError> {
        Ok(
            BulkEmailValidateV2ResponseEmailResponseItemAddressSecurity {
                threat_score: self.threat_score,
                is_tor: self.is_tor,
                is_proxy: self.is_proxy,
                proxy_type: self.proxy_type,
                proxy_provider: self.proxy_provider,
                is_anonymous: self.is_anonymous,
                is_known_attacker: self.is_known_attacker,
                is_spam: self.is_spam,
                is_bot: self.is_bot,
                is_cloud_provider: self.is_cloud_provider,
                cloud_provider: self.cloud_provider,
            },
        )
    }
}
