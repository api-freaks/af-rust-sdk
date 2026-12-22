pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DomainSslChainLookupResponseSslCertificatesItemExtensions {
    #[serde(rename = "authorityKeyIdentifier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority_key_identifier: Option<String>,
    #[serde(rename = "subjectKeyIdentifier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_key_identifier: Option<String>,
    #[serde(rename = "keyUsages")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_usages: Option<Vec<String>>,
    #[serde(rename = "extendedKeyUsages")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_key_usages: Option<Vec<String>>,
    #[serde(rename = "crlDistributionPoints")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crl_distribution_points: Option<Vec<String>>,
    #[serde(rename = "authorityInfoAccess")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority_info_access:
        Option<DomainSslChainLookupResponseSslCertificatesItemExtensionsAuthorityInfoAccess>,
    #[serde(rename = "subjectAlternativeNames")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_alternative_names:
        Option<DomainSslChainLookupResponseSslCertificatesItemExtensionsSubjectAlternativeNames>,
    #[serde(rename = "certificatePolicies")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_policies: Option<
        Vec<DomainSslChainLookupResponseSslCertificatesItemExtensionsCertificatePoliciesItem>,
    >,
}

impl DomainSslChainLookupResponseSslCertificatesItemExtensions {
    pub fn builder() -> DomainSslChainLookupResponseSslCertificatesItemExtensionsBuilder {
        <DomainSslChainLookupResponseSslCertificatesItemExtensionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainSslChainLookupResponseSslCertificatesItemExtensionsBuilder {
    authority_key_identifier: Option<String>,
    subject_key_identifier: Option<String>,
    key_usages: Option<Vec<String>>,
    extended_key_usages: Option<Vec<String>>,
    crl_distribution_points: Option<Vec<String>>,
    authority_info_access:
        Option<DomainSslChainLookupResponseSslCertificatesItemExtensionsAuthorityInfoAccess>,
    subject_alternative_names:
        Option<DomainSslChainLookupResponseSslCertificatesItemExtensionsSubjectAlternativeNames>,
    certificate_policies: Option<
        Vec<DomainSslChainLookupResponseSslCertificatesItemExtensionsCertificatePoliciesItem>,
    >,
}

impl DomainSslChainLookupResponseSslCertificatesItemExtensionsBuilder {
    pub fn authority_key_identifier(mut self, value: impl Into<String>) -> Self {
        self.authority_key_identifier = Some(value.into());
        self
    }

    pub fn subject_key_identifier(mut self, value: impl Into<String>) -> Self {
        self.subject_key_identifier = Some(value.into());
        self
    }

    pub fn key_usages(mut self, value: Vec<String>) -> Self {
        self.key_usages = Some(value);
        self
    }

    pub fn extended_key_usages(mut self, value: Vec<String>) -> Self {
        self.extended_key_usages = Some(value);
        self
    }

    pub fn crl_distribution_points(mut self, value: Vec<String>) -> Self {
        self.crl_distribution_points = Some(value);
        self
    }

    pub fn authority_info_access(
        mut self,
        value: DomainSslChainLookupResponseSslCertificatesItemExtensionsAuthorityInfoAccess,
    ) -> Self {
        self.authority_info_access = Some(value);
        self
    }

    pub fn subject_alternative_names(
        mut self,
        value: DomainSslChainLookupResponseSslCertificatesItemExtensionsSubjectAlternativeNames,
    ) -> Self {
        self.subject_alternative_names = Some(value);
        self
    }

    pub fn certificate_policies(
        mut self,
        value: Vec<
            DomainSslChainLookupResponseSslCertificatesItemExtensionsCertificatePoliciesItem,
        >,
    ) -> Self {
        self.certificate_policies = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DomainSslChainLookupResponseSslCertificatesItemExtensions`].
    pub fn build(
        self,
    ) -> Result<DomainSslChainLookupResponseSslCertificatesItemExtensions, BuildError> {
        Ok(DomainSslChainLookupResponseSslCertificatesItemExtensions {
            authority_key_identifier: self.authority_key_identifier,
            subject_key_identifier: self.subject_key_identifier,
            key_usages: self.key_usages,
            extended_key_usages: self.extended_key_usages,
            crl_distribution_points: self.crl_distribution_points,
            authority_info_access: self.authority_info_access,
            subject_alternative_names: self.subject_alternative_names,
            certificate_policies: self.certificate_policies,
        })
    }
}
