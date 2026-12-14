//! Laravel for Rust adapters for PHP's `intervention/validation` rules.
//!
//! The rules skip missing or null values and empty strings. The Laravel validator also skips
//! blank strings before calling non-implicit rules. Add `required` for mandatory fields.
//!
//! ```
//! use laravel::validation::{Rule, Rules};
//! use laravel_rust_validation::Iban;
//!
//! let _rules = Rules::new().field("iban", [Rule::required(), Iban::new().into()]);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod provider;

/// Laravel equivalents of PHP's `Intervention\Validation\Rules`, including rules with built-in names.
///
/// ```
/// use laravel_rust_validation::rules;
/// let _rule = rules::Ulid::new();
/// ```
pub mod rules;

pub use laravel_rust_validation_core::{
    CountryCodeFormat, CurrencyCodeFormat, RULE_SHORTNAMES, RuleCheck, ValidationCoreError, messages,
};
pub use provider::{RuleRegistry, ValidationServiceProvider, rule_by_name};
pub use rules::{
    AustrianInsuranceNumber, Base64 as InterventionBase64, Bic, CamelCase, Cidr, CountryCode, CreditCard,
    CurrencyCode, DataUri, DomainName, Ean, Grid, Gtin, HexadecimalColor, HslColor, HsvColor, HtmlClean,
    Iban, Imei, Isbn, Isin, Isrc, Issn, Jwt, KebabCase, LanguageCode, LanguageTag, LatLng, Latitude,
    Longitude, Lowercase as InterventionLowercase, Luhn, MimeType, PostalCode, Semver, Slug, SnakeCase,
    TitleCase, Ulid as InterventionUlid, Uppercase as InterventionUppercase, Username, Vin,
};

/// Return the version of this Rust package. In PHP, Composer supplies package versions.
///
/// ```
/// assert_eq!(laravel_rust_validation::version(), env!("CARGO_PKG_VERSION"));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
