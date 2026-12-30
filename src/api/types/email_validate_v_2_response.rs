pub use crate::prelude::*;

/// Validation result for one email address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EmailValidateV2Response {
    /// Whether the validation finished. `false` when it could not be completed, for example on a timeout. The response is then still a 200, without `riskScore` and `riskLevel`.
    #[serde(default)]
    pub success: bool,
    /// The email address submitted for validation, as sent.
    #[serde(default)]
    pub email: String,
    /// The label sent in the request. Returned only when a `name` was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Deliverability assessment, always one of five values. `valid`: the mail server accepted the mailbox. `accept_all`: the server accepted the address, but the domain accepts every address, so the mailbox itself is unconfirmed. `invalid`: the address cannot receive mail. `risky`: the mailbox exists but delivery is likely to fail. `unknown`: no definite answer could be obtained, for example when the server asked to try again later or would not talk to the verifier.
    pub status: EmailValidateV2ResponseStatus,
    /// Whether the address is well-formed (RFC 5322). When `false`, `status` is always `invalid` and `reason` is `invalid_email` or `invalid_domain`.
    #[serde(rename = "validSyntax")]
    #[serde(default)]
    pub valid_syntax: bool,
    /// A fixed code for the outcome, always present. Branch on it rather than showing it to people. `accepted_email`: the mailbox was accepted, with status `valid`, or `accept_all` when the domain is catch-all. `rejected_email`: the mail server rejected the mailbox, status `invalid`. `invalid_email`: the address is malformed, for example a doubled @ sign, a space or a trailing dot, status `invalid`. `invalid_domain`: the domain is not a real domain name, has no MX record or accepts no mail, status `invalid`. `mailbox_full`: the mailbox is full, status `risky`. `greylisted`: the server asked the verifier to try again later, status `unknown`, and a later check often succeeds. `unavailable_smtp`: the mail server would not talk to the verifier, status `unknown`. `timeout`: the check could not finish in time. With status `unknown`, try the address again. With status `accept_all`, the domain accepts mail but the mailbox could not be confirmed in time, for example at a catch-all free provider such as Yahoo, and checking again shortly after usually gives `valid` or `invalid`. `unknown`: the outcome could not be determined, status `unknown`.
    pub reason: EmailValidateV2ResponseReason,
    /// A sentence for the outcome, meant for display. Left out when `status` is `valid`. The wording may change, so base logic on `status` and `reason`, not on this text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// How risky it is to accept this address, from 0 (lowest risk) to 100 (highest). It combines the verification result, the domain's reputation (disposable, spam, alias service, free provider), whether it is a role account and, if `ip` is sent, the reputation of that IP address. Left out when `success` is `false`: treat a missing score as unknown, not as low risk.
    #[serde(rename = "riskScore")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_score: Option<i64>,
    /// Band for `riskScore`, sent exactly when `riskScore` is. Branch on this rather than on fixed score numbers, since the cut-offs may be tuned. `low`: 0 to 29. `medium`: 30 to 69. `high`: 70 to 100.
    #[serde(rename = "riskLevel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<EmailValidateV2ResponseRiskLevel>,
    /// Domain of the email address, with its reputation flags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<EmailValidateV2ResponseDomain>,
    /// Mailbox-level signals. Left out for a malformed address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<EmailValidateV2ResponseAccount>,
    /// DNS records of the email domain. Left out when the domain publishes neither an MX nor an A record, and for a malformed address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<EmailValidateV2ResponseDns>,
    /// The IP address sent in the request. Returned only when an `ip` was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Geolocation and security data for the IP address. Returned only when an `ip` was sent. An invalid or reserved IP returns only `validIpAddress`, set to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<EmailValidateV2ResponseAddress>,
}

impl EmailValidateV2Response {
    pub fn builder() -> EmailValidateV2ResponseBuilder {
        <EmailValidateV2ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailValidateV2ResponseBuilder {
    success: Option<bool>,
    email: Option<String>,
    name: Option<String>,
    status: Option<EmailValidateV2ResponseStatus>,
    valid_syntax: Option<bool>,
    reason: Option<EmailValidateV2ResponseReason>,
    message: Option<String>,
    risk_score: Option<i64>,
    risk_level: Option<EmailValidateV2ResponseRiskLevel>,
    domain: Option<EmailValidateV2ResponseDomain>,
    account: Option<EmailValidateV2ResponseAccount>,
    dns: Option<EmailValidateV2ResponseDns>,
    ip: Option<String>,
    address: Option<EmailValidateV2ResponseAddress>,
}

impl EmailValidateV2ResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: EmailValidateV2ResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn valid_syntax(mut self, value: bool) -> Self {
        self.valid_syntax = Some(value);
        self
    }

    pub fn reason(mut self, value: EmailValidateV2ResponseReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn risk_score(mut self, value: i64) -> Self {
        self.risk_score = Some(value);
        self
    }

    pub fn risk_level(mut self, value: EmailValidateV2ResponseRiskLevel) -> Self {
        self.risk_level = Some(value);
        self
    }

    pub fn domain(mut self, value: EmailValidateV2ResponseDomain) -> Self {
        self.domain = Some(value);
        self
    }

    pub fn account(mut self, value: EmailValidateV2ResponseAccount) -> Self {
        self.account = Some(value);
        self
    }

    pub fn dns(mut self, value: EmailValidateV2ResponseDns) -> Self {
        self.dns = Some(value);
        self
    }

    pub fn ip(mut self, value: impl Into<String>) -> Self {
        self.ip = Some(value.into());
        self
    }

    pub fn address(mut self, value: EmailValidateV2ResponseAddress) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmailValidateV2Response`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](EmailValidateV2ResponseBuilder::success)
    /// - [`email`](EmailValidateV2ResponseBuilder::email)
    /// - [`status`](EmailValidateV2ResponseBuilder::status)
    /// - [`valid_syntax`](EmailValidateV2ResponseBuilder::valid_syntax)
    /// - [`reason`](EmailValidateV2ResponseBuilder::reason)
    pub fn build(self) -> Result<EmailValidateV2Response, BuildError> {
        Ok(EmailValidateV2Response {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            name: self.name,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            valid_syntax: self
                .valid_syntax
                .ok_or_else(|| BuildError::missing_field("valid_syntax"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            message: self.message,
            risk_score: self.risk_score,
            risk_level: self.risk_level,
            domain: self.domain,
            account: self.account,
            dns: self.dns,
            ip: self.ip,
            address: self.address,
        })
    }
}
