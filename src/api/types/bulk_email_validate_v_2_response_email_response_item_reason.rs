pub use crate::prelude::*;

/// A fixed code for the outcome, always present. Branch on it rather than showing it to people. `accepted_email`: the mailbox was accepted, with status `valid`, or `accept_all` when the domain is catch-all. `rejected_email`: the mail server rejected the mailbox, status `invalid`. `invalid_email`: the address is malformed, for example a doubled @ sign, a space or a trailing dot, status `invalid`. `invalid_domain`: the domain is not a real domain name, has no MX record or accepts no mail, status `invalid`. `mailbox_full`: the mailbox is full, status `risky`. `greylisted`: the server asked the verifier to try again later, status `unknown`, and a later check often succeeds. `unavailable_smtp`: the mail server would not talk to the verifier, status `unknown`. `timeout`: the check could not finish in time. With status `unknown`, try the address again. With status `accept_all`, the domain accepts mail but the mailbox could not be confirmed in time, for example at a catch-all free provider such as Yahoo, and checking again shortly after usually gives `valid` or `invalid`. `unknown`: the outcome could not be determined, status `unknown`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BulkEmailValidateV2ResponseEmailResponseItemReason {
    AcceptedEmail,
    RejectedEmail,
    InvalidEmail,
    InvalidDomain,
    MailboxFull,
    Greylisted,
    UnavailableSmtp,
    Timeout,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BulkEmailValidateV2ResponseEmailResponseItemReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AcceptedEmail => serializer.serialize_str("accepted_email"),
            Self::RejectedEmail => serializer.serialize_str("rejected_email"),
            Self::InvalidEmail => serializer.serialize_str("invalid_email"),
            Self::InvalidDomain => serializer.serialize_str("invalid_domain"),
            Self::MailboxFull => serializer.serialize_str("mailbox_full"),
            Self::Greylisted => serializer.serialize_str("greylisted"),
            Self::UnavailableSmtp => serializer.serialize_str("unavailable_smtp"),
            Self::Timeout => serializer.serialize_str("timeout"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BulkEmailValidateV2ResponseEmailResponseItemReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "accepted_email" => Ok(Self::AcceptedEmail),
            "rejected_email" => Ok(Self::RejectedEmail),
            "invalid_email" => Ok(Self::InvalidEmail),
            "invalid_domain" => Ok(Self::InvalidDomain),
            "mailbox_full" => Ok(Self::MailboxFull),
            "greylisted" => Ok(Self::Greylisted),
            "unavailable_smtp" => Ok(Self::UnavailableSmtp),
            "timeout" => Ok(Self::Timeout),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BulkEmailValidateV2ResponseEmailResponseItemReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AcceptedEmail => write!(f, "accepted_email"),
            Self::RejectedEmail => write!(f, "rejected_email"),
            Self::InvalidEmail => write!(f, "invalid_email"),
            Self::InvalidDomain => write!(f, "invalid_domain"),
            Self::MailboxFull => write!(f, "mailbox_full"),
            Self::Greylisted => write!(f, "greylisted"),
            Self::UnavailableSmtp => write!(f, "unavailable_smtp"),
            Self::Timeout => write!(f, "timeout"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
