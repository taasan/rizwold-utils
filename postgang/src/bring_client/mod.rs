//! Client for the [Bring postal code API](https://developer.bring.com/api/postal-code/).
use core::fmt::{self, Debug, Display};

use ureq::http::HeaderValue;

const HEADER_UID: &str = "X-Mybring-API-Uid";
const HEADER_KEY: &str = "X-Mybring-API-Key";
const NORWAY: &str = "no";
const INVALID_NORWEGIAN_POST_CODE: &str =
    "Invalid postal code format for Norway. Postal code must be numeric and consist of 4 digits";

#[derive(Debug, Clone, Copy)]
/// Represents a norwegian postal code.
///
/// Postal codes must be numeric and consist of 4 digits
///
/// ```
/// use postgang::bring_client::NorwegianPostalCode;
/// let postal_code = "0001".parse::<NorwegianPostalCode>().unwrap();
/// assert_eq!(postal_code.to_string(), "0001");
/// assert!("10000".parse::<NorwegianPostalCode>().is_err());
/// assert!("999".parse::<NorwegianPostalCode>().is_err());
/// ```
pub struct NorwegianPostalCode(u16);

#[derive(Debug)]
/// A possible error when converting a [`NorwegianPostalCode`] from a string.
pub struct InvalidPostalCode(&'static str);

impl Display for InvalidPostalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl core::str::FromStr for NorwegianPostalCode {
    type Err = InvalidPostalCode;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() != 4 || !value.bytes().all(|c| c.is_ascii_digit()) {
            Err(InvalidPostalCode(INVALID_NORWEGIAN_POST_CODE))
        } else {
            Ok(Self(value.parse().map_err(|_| {
                InvalidPostalCode(INVALID_NORWEGIAN_POST_CODE)
            })?))
        }
    }
}

impl Display for NorwegianPostalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("{:04}", self.0))
    }
}

#[derive(Clone)]
/// API key to be used by the HTTP client.
///
/// The header is marked sensitive as to not leak secrets in log output.
pub struct ApiKey(HeaderValue);

impl ApiKey {
    #[must_use]
    /// Create a new [`ApiKey`] from [`HeaderValue`].
    fn new(value: HeaderValue) -> Self {
        if value.is_sensitive() {
            Self(value)
        } else {
            let mut value = value;
            value.set_sensitive(true);
            Self(value)
        }
    }
}

impl Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ApiKey").field(&self.0).finish()
    }
}

impl core::str::FromStr for ApiKey {
    type Err = InvalidApiKey;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(
            HeaderValue::from_str(value).map_err(|_| InvalidApiKey)?,
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::ApiKey;

    #[test]
    fn test_parse_api_key_str() {
        let x = "aaaa".parse::<ApiKey>().unwrap();
        assert!(x.0.is_sensitive());
    }
}

#[derive(Debug)]
/// A possible error when converting an [`ApiKey`] from a string.
pub struct InvalidApiKey;

#[derive(Debug, Clone)]
/// API user id to be used by the HTTP client.
pub struct ApiUid(HeaderValue);

#[derive(Debug)]
/// A possible error when converting an [`ApiUid`] from a string.
pub struct InvalidApiUid;

impl core::str::FromStr for ApiUid {
    type Err = InvalidApiUid;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            HeaderValue::from_str(value).map_err(|_| InvalidApiUid)?,
        ))
    }
}

pub mod mailbox_delivery_dates;
