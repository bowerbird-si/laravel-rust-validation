// Source for rule implementations in this module and its children:
// intervention/validation 4.7.0 (MIT), src/Rules and src/AbstractRule.php.
// https://github.com/Intervention/validation/tree/ee0d1c3de8c30e685c8ff7fae05ca8d537d828ab

use crate::RuleCheck;

macro_rules! unit_rule {
    ($name:ident, $php:literal, $short:literal, $example:literal, $check:expr) => {
        #[doc = concat!(
                            "PHP `Intervention\\Validation\\Rules\\", $php, "`.\n\n",
                            "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
                            "assert!(", stringify!($name), ".is_valid(", stringify!($example), "));\n```"
                        )]
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name;

        impl RuleCheck for $name {
            fn is_valid(&self, value: &str) -> bool {
                ($check)(value)
            }

            fn shortname(&self) -> &'static str {
                $short
            }
        }
    };
}

macro_rules! length_rule {
    ($name:ident, $php:literal, $short:literal, $example:literal, $length:literal, $defaults:expr, $check:expr) => {
        #[doc = concat!(
            "PHP `Intervention\\Validation\\Rules\\", $php, "`.\n\n",
            "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
            "assert!(", stringify!($name), "::default().is_valid(", stringify!($example), "));\n```"
        )]
        #[derive(Clone, Debug)]
        pub struct $name {
            lengths: std::borrow::Cow<'static, [usize]>,
        }

        impl $name {
            #[doc = concat!(
                "Use the default lengths from PHP `", $php, "::__construct`.\n\n",
                "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
                "assert!(", stringify!($name), "::new().is_valid(", stringify!($example), "));\n```"
            )]
            pub const fn new() -> Self {
                Self { lengths: std::borrow::Cow::Borrowed($defaults) }
            }

            #[doc = concat!(
                "Set the allowed lengths, equivalent to the PHP `", $php, "` constructor argument.\n\n",
                "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
                "assert!(", stringify!($name), "::with_lengths([", stringify!($length), "]).is_valid(",
                stringify!($example), "));\n```"
            )]
            pub fn with_lengths(lengths: impl Into<Vec<usize>>) -> Self {
                Self { lengths: std::borrow::Cow::Owned(lengths.into()) }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl RuleCheck for $name {
            fn is_valid(&self, value: &str) -> bool {
                ($check)(value, &self.lengths)
            }

            fn shortname(&self) -> &'static str {
                $short
            }
        }
    };
}

mod colors_and_geo;
mod formats;
mod identifiers;
mod locale;
mod postal;
mod text;
mod values;

pub use colors_and_geo::*;
pub use formats::*;
pub use identifiers::*;
pub use locale::*;
pub use postal::PostalCode;
pub use text::*;

/// Sorted PHP shortnames registered by `ValidationServiceProvider`.
///
/// ```
/// use laravel_rust_validation_core::RULE_SHORTNAMES;
/// assert_eq!(RULE_SHORTNAMES.len(), 42);
/// assert!(RULE_SHORTNAMES.binary_search(&"iban").is_ok());
/// ```
pub const RULE_SHORTNAMES: &[&str] = &[
    "austrianinsurancenumber",
    "base64",
    "bic",
    "camelcase",
    "cidr",
    "countrycode",
    "creditcard",
    "currencycode",
    "datauri",
    "domainname",
    "ean",
    "grid",
    "gtin",
    "hexadecimalcolor",
    "hslcolor",
    "hsvcolor",
    "htmlclean",
    "iban",
    "imei",
    "isbn",
    "isin",
    "isrc",
    "issn",
    "jwt",
    "kebabcase",
    "languagecode",
    "languagetag",
    "latitude",
    "latlng",
    "longitude",
    "lowercase",
    "luhn",
    "mimetype",
    "postalcode",
    "semver",
    "slug",
    "snakecase",
    "titlecase",
    "ulid",
    "uppercase",
    "username",
    "vin",
];

// PCRE's dollar anchor also matches before one final LF.
fn before_final_lf(value: &str) -> &str {
    value.strip_suffix('\n').unwrap_or(value)
}

fn digits(value: &[u8]) -> bool {
    !value.is_empty() && value.iter().all(u8::is_ascii_digit)
}

fn ascii_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
