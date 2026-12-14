use crate::ValidationCoreError;

use super::{RuleCheck, values};

/// PHP `CountryCode` constructor formats.
///
/// ```
/// use laravel_rust_validation_core::CountryCodeFormat;
/// assert_eq!(CountryCodeFormat::try_from_str("alpha3").ok(), Some(CountryCodeFormat::Alpha3));
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum CountryCodeFormat {
    /// PHP `CountryCode::ALPHA2`, two ASCII letters.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CountryCode, CountryCodeFormat, RuleCheck};
    /// assert!(CountryCode::new(CountryCodeFormat::Alpha2).is_valid("BE"));
    /// ```
    #[default]
    Alpha2,
    /// PHP `CountryCode::ALPHA3`, three ASCII letters.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CountryCode, CountryCodeFormat, RuleCheck};
    /// assert!(CountryCode::new(CountryCodeFormat::Alpha3).is_valid("BEL"));
    /// ```
    Alpha3,
    /// PHP `CountryCode::NUMERIC`, three digits with leading zeros preserved.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CountryCode, CountryCodeFormat, RuleCheck};
    /// assert!(CountryCode::new(CountryCodeFormat::Numeric).is_valid("056"));
    /// ```
    Numeric,
}

impl CountryCodeFormat {
    /// Parse a PHP `CountryCode` constructor format.
    ///
    /// ```
    /// use laravel_rust_validation_core::CountryCodeFormat;
    /// assert_eq!(CountryCodeFormat::try_from_str("numeric").ok(), Some(CountryCodeFormat::Numeric));
    /// ```
    pub fn try_from_str(format: &str) -> Result<Self, ValidationCoreError> {
        match format {
            "alpha2" => Ok(Self::Alpha2),
            "alpha3" => Ok(Self::Alpha3),
            "numeric" => Ok(Self::Numeric),
            _ => Err(ValidationCoreError::InvalidFormat {
                rule: "countrycode",
                format: format.into(),
            }),
        }
    }

    fn codes(self) -> &'static [&'static str] {
        match self {
            Self::Alpha2 => values::COUNTRY_ALPHA2,
            Self::Alpha3 => values::COUNTRY_ALPHA3,
            Self::Numeric => values::COUNTRY_NUMERIC,
        }
    }
}

/// PHP `CurrencyCode` constructor formats.
///
/// ```
/// use laravel_rust_validation_core::CurrencyCodeFormat;
/// assert_eq!(CurrencyCodeFormat::try_from_str("alpha").ok(), Some(CurrencyCodeFormat::Alpha));
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum CurrencyCodeFormat {
    /// PHP `CurrencyCode::ALPHA`, three letters.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CurrencyCode, CurrencyCodeFormat, RuleCheck};
    /// assert!(CurrencyCode::new(CurrencyCodeFormat::Alpha).is_valid("EUR"));
    /// ```
    #[default]
    Alpha,
    /// PHP `CurrencyCode::NUMERIC`, three digits.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CurrencyCode, CurrencyCodeFormat, RuleCheck};
    /// assert!(CurrencyCode::new(CurrencyCodeFormat::Numeric).is_valid("978"));
    /// ```
    Numeric,
}

impl CurrencyCodeFormat {
    /// Parse a PHP `CurrencyCode` constructor format.
    ///
    /// ```
    /// use laravel_rust_validation_core::CurrencyCodeFormat;
    /// assert!(CurrencyCodeFormat::try_from_str("other").is_err());
    /// ```
    pub fn try_from_str(format: &str) -> Result<Self, ValidationCoreError> {
        match format {
            "alpha" => Ok(Self::Alpha),
            "numeric" => Ok(Self::Numeric),
            _ => Err(ValidationCoreError::InvalidFormat {
                rule: "currencycode",
                format: format.into(),
            }),
        }
    }

    fn codes(self) -> &'static [&'static str] {
        match self {
            Self::Alpha => values::CURRENCY_ALPHA,
            Self::Numeric => values::CURRENCY_NUMERIC,
        }
    }
}

macro_rules! registry_rule {
    ($name:ident, $format:ident, $default:ident, $short:literal, $valid:literal, $lower:literal, $config:literal) => {
        #[doc = concat!(
            "PHP `Intervention\\Validation\\Rules\\", stringify!($name), "`.\n\n",
            "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
            "assert!(", stringify!($name), "::default().is_valid(", stringify!($valid), "));\n```"
        )]
        #[derive(Clone, Copy, Debug)]
        pub struct $name {
            format: $format,
            strict: bool,
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new($format::$default)
            }
        }

        impl $name {
            #[doc = concat!(
                "Choose the format and use PHP `", stringify!($name), "`'s default case-sensitive matching.\n\n",
                "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), ", ",
                stringify!($format), "};\nassert!(", stringify!($name), "::new(", stringify!($format),
                "::", stringify!($default), ").is_valid(", stringify!($valid), "));\n```"
            )]
            pub const fn new(format: $format) -> Self {
                Self { format, strict: true }
            }

            #[doc = concat!(
                "Construct a rule using the PHP `", stringify!($name), "` format string.\n\n",
                "```\nuse laravel_rust_validation_core::", stringify!($name), ";\n",
                "assert!(", stringify!($name), "::try_from_str(", stringify!($config), ").is_ok());\n```"
            )]
            pub fn try_from_str(format: &str) -> Result<Self, ValidationCoreError> {
                $format::try_from_str(format).map(Self::new)
            }

            #[doc = concat!(
                "Set PHP `", stringify!($name), "`'s strict case option.\n\n",
                "```\nuse laravel_rust_validation_core::{RuleCheck, ", stringify!($name), "};\n",
                "assert!(", stringify!($name), "::default().strict(false).is_valid(", stringify!($lower), "));\n```"
            )]
            pub const fn strict(mut self, strict: bool) -> Self {
                self.strict = strict;
                self
            }
        }

        impl RuleCheck for $name {
            fn is_valid(&self, value: &str) -> bool {
                registry_contains(self.format.codes(), value, self.strict, true)
            }

            fn shortname(&self) -> &'static str {
                $short
            }
        }
    };
}

registry_rule!(
    CountryCode,
    CountryCodeFormat,
    Alpha2,
    "countrycode",
    "BE",
    "be",
    "alpha2"
);
registry_rule!(
    CurrencyCode,
    CurrencyCodeFormat,
    Alpha,
    "currencycode",
    "EUR",
    "eur",
    "alpha"
);

fn registry_contains(codes: &[&str], value: &str, strict: bool, uppercase: bool) -> bool {
    if strict {
        return codes.binary_search(&value).is_ok();
    }
    let mut buffer = [0; 3];
    let Some(normalized) = buffer.get_mut(..value.len()) else {
        return false;
    };
    for (out, byte) in normalized.iter_mut().zip(value.bytes()) {
        *out = if uppercase {
            byte.to_ascii_uppercase()
        } else {
            byte.to_ascii_lowercase()
        };
    }
    std::str::from_utf8(normalized).is_ok_and(|code| codes.binary_search(&code).is_ok())
}

/// PHP `Intervention\Validation\Rules\LanguageCode`.
///
/// ```
/// use laravel_rust_validation_core::{LanguageCode, RuleCheck};
/// assert!(LanguageCode::default().is_valid("en"));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct LanguageCode {
    strict: bool,
}

impl Default for LanguageCode {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageCode {
    /// Use the PHP `LanguageCode` default case-sensitive matching.
    ///
    /// ```
    /// use laravel_rust_validation_core::{LanguageCode, RuleCheck};
    /// assert!(!LanguageCode::new().is_valid("EN"));
    /// ```
    pub const fn new() -> Self {
        Self { strict: true }
    }

    /// Set PHP `LanguageCode`'s strict case option.
    ///
    /// ```
    /// use laravel_rust_validation_core::{LanguageCode, RuleCheck};
    /// assert!(LanguageCode::new().strict(false).is_valid("EN"));
    /// ```
    pub const fn strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }
}

impl RuleCheck for LanguageCode {
    fn is_valid(&self, value: &str) -> bool {
        registry_contains(values::LANGUAGE, value, self.strict, false)
    }

    fn shortname(&self) -> &'static str {
        "languagecode"
    }
}

/// PHP `Intervention\Validation\Rules\LanguageTag` with literal delimiters.
///
/// ```
/// use laravel_rust_validation_core::{LanguageTag, RuleCheck};
/// assert!(LanguageTag::new().is_valid("en-GB"));
/// ```
#[derive(Clone, Debug)]
pub struct LanguageTag {
    delimiter: std::borrow::Cow<'static, str>,
    allow_script: bool,
    allow_region: bool,
    allow_variants: bool,
    allow_extensions: bool,
    allow_private_use: bool,
    strict: bool,
}

impl Default for LanguageTag {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! tag_flag {
    ($name:ident, $php:literal, $enabled:literal, $sample:literal) => {
        #[doc = concat!(
            "Set PHP `LanguageTag`'s `", $php, "` option.\n\n",
            "```\nuse laravel_rust_validation_core::{LanguageTag, RuleCheck};\n",
            "assert!(LanguageTag::new().", stringify!($name), "(", stringify!($enabled), ").is_valid(",
            stringify!($sample), "));\n```"
        )]
        pub const fn $name(mut self, enabled: bool) -> Self {
            self.$name = enabled;
            self
        }
    };
}

impl LanguageTag {
    /// Use PHP `LanguageTag` defaults, permitting an optional region.
    ///
    /// ```
    /// use laravel_rust_validation_core::{LanguageTag, RuleCheck};
    /// assert!(LanguageTag::new().is_valid("de-DE"));
    /// ```
    pub const fn new() -> Self {
        Self {
            delimiter: std::borrow::Cow::Borrowed("-"),
            allow_script: false,
            allow_region: true,
            allow_variants: false,
            allow_extensions: false,
            allow_private_use: false,
            strict: true,
        }
    }

    /// Set the PHP `LanguageTag` delimiter as a literal string. Empty delimiters reject input.
    ///
    /// ```
    /// use laravel_rust_validation_core::{LanguageTag, RuleCheck};
    /// assert!(LanguageTag::new().delimiter("_").is_valid("de_DE"));
    /// ```
    pub fn delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = std::borrow::Cow::Owned(delimiter.into());
        self
    }

    tag_flag!(allow_script, "allowScript", true, "zh-Hans-CN");
    tag_flag!(allow_region, "allowRegion", false, "de");
    tag_flag!(allow_variants, "allowVariants", true, "de-1996");
    tag_flag!(allow_extensions, "allowExtensions", true, "en-u-ca-gregory");
    tag_flag!(allow_private_use, "allowPrivateUse", true, "en-x-example");
    tag_flag!(strict, "strict", false, "EN-gb");

    fn script(&self, part: &str) -> bool {
        let [first, rest @ ..] = part.as_bytes() else {
            return false;
        };
        part.len() == 4
            && if self.strict {
                first.is_ascii_uppercase() && rest.iter().all(u8::is_ascii_lowercase)
            } else {
                part.bytes().all(|b| b.is_ascii_alphabetic())
            }
    }

    fn private_marker(&self, part: &str) -> bool {
        part == "x" || !self.strict && part == "X"
    }
    fn strip_delim<'a>(&self, input: &'a str) -> Option<&'a str> {
        let d = self.delimiter.as_ref();
        let (head, tail) = input.split_at_checked(d.len())?;
        let matches = if self.strict {
            head == d
        } else {
            head.eq_ignore_ascii_case(d)
        };
        matches.then_some(tail)
    }

    fn take_subtag<'a>(
        &self,
        rest: &'a str,
        min: usize,
        max: usize,
        predicate: impl Fn(&str) -> bool,
    ) -> Option<(&'a str, &'a str)> {
        let after_delim = self.strip_delim(rest)?;
        for len in min..=max {
            let Some((part, tail)) = after_delim.split_at_checked(len) else {
                break;
            };
            if (tail.is_empty() || self.strip_delim(tail).is_some()) && predicate(part) {
                return Some((part, tail));
            }
        }
        None
    }
}

impl RuleCheck for LanguageTag {
    fn is_valid(&self, value: &str) -> bool {
        if self.delimiter.is_empty() {
            return false;
        }
        let Some((lang, mut rest)) = value.split_at_checked(2) else {
            return false;
        };
        if !LanguageCode::new().strict(self.strict).is_valid(lang) {
            return false;
        }
        if self.allow_script
            && let Some((_, next)) = self.take_subtag(rest, 4, 4, |part| self.script(part))
        {
            rest = next;
        }
        if self.allow_region
            && let Some((region, next)) =
                self.take_subtag(rest, 2, 2, |part| part.bytes().all(|b| b.is_ascii_alphabetic()))
        {
            if !CountryCode::default().strict(self.strict).is_valid(region) {
                return false;
            }
            rest = next;
        }
        if self.allow_variants {
            while let Some((_, next)) = self.take_subtag(rest, 4, 8, |part| {
                (part.len() == 4 && part.as_bytes()[0].is_ascii_digit() || (5..=8).contains(&part.len()))
                    && part.bytes().all(|b| b.is_ascii_alphanumeric())
            }) {
                rest = next;
            }
        }
        if self.allow_extensions
            && let Some((_, after_singleton)) = self.take_subtag(rest, 1, 1, |part| {
                part.as_bytes()[0].is_ascii_alphanumeric() && !part.eq_ignore_ascii_case("x")
            })
        {
            let Some((_, mut ext_rest)) = self.take_subtag(after_singleton, 2, 8, |part| alnum_part(part, 2))
            else {
                return false;
            };
            while let Some((_, next)) = self.take_subtag(ext_rest, 2, 8, |part| alnum_part(part, 2)) {
                ext_rest = next;
            }
            rest = ext_rest;
        }
        if self.allow_private_use
            && let Some((_, after_x)) = self.take_subtag(rest, 1, 1, |part| self.private_marker(part))
        {
            let Some((_, mut priv_rest)) = self.take_subtag(after_x, 1, 8, |part| alnum_part(part, 1)) else {
                return false;
            };
            while let Some((_, next)) = self.take_subtag(priv_rest, 1, 8, |part| alnum_part(part, 1)) {
                priv_rest = next;
            }
            return priv_rest.is_empty();
        }
        rest.is_empty()
    }

    fn shortname(&self) -> &'static str {
        "languagetag"
    }
}

fn alnum_part(part: &str, min: usize) -> bool {
    (min..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_tag_matches_literal_delimiter_at_subtag_boundaries() {
        let rule = LanguageTag::new().delimiter("e");
        assert!(rule.is_valid("eneGB"));
        assert!(rule.is_valid("en"));
        assert!(!rule.is_valid("en-GB"));
        assert!(!LanguageTag::new().is_valid("en-GB\n"));
        assert!(LanguageTag::new().delimiter(".").is_valid("en.GB"));
        assert!(!LanguageTag::new().delimiter(".").is_valid("en-GB"));
    }
}
