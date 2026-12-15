use laravel::validation::{Field, InputValue, Rule, RuleError, ValidationRule};
use laravel_rust_validation_core as core;

use crate::{CountryCodeFormat, CurrencyCodeFormat, RuleCheck, ValidationCoreError, messages};

#[derive(Clone, Debug, Default)]
struct RuleMessage {
    custom: Option<String>,
    localized: Option<&'static str>,
}

impl RuleMessage {
    fn reject(&self, field: &Field<'_>, shortname: &'static str) -> RuleError {
        field.reject(
            self.custom
                .as_deref()
                .or(self.localized)
                .or_else(|| messages::default_en(shortname))
                .unwrap_or("The :attribute is invalid."),
        )
    }

    fn set_catalog(&mut self, catalog: messages::Catalog, shortname: &str) {
        self.localized = catalog
            .binary_search_by_key(&shortname, |(name, _)| name)
            .ok()
            .map(|index| catalog[index].1);
    }
}

fn text(value: &InputValue) -> Option<&str> {
    value.as_str()
}

fn integer_text(value: &InputValue) -> Option<&str> {
    if let Some(number) = value.as_number()
        && number.as_i64().is_some()
    {
        Some(number.as_str())
    } else {
        text(value)
    }
}

macro_rules! laravel_rule {
    ($name:ident, $php:literal, $short:literal, $input:ident, $valid:expr) => {
        impl $name {
            #[doc = concat!(
                "Override the rejection message for PHP `", $php, "`. Laravel expands `:attribute`.\n\n",
                "```\nuse laravel_rust_validation::rules::", stringify!($name), ";\n",
                "let _rule = ", stringify!($name), "::new().message(\"Check the :attribute.\");\n```"
            )]
            #[must_use]
            pub fn message(mut self, message: impl Into<String>) -> Self {
                self.message.custom = Some(message.into());
                self
            }

            #[doc = concat!(
                "Select the PHP `", $php, "` translation. Missing entries use English, and custom messages take precedence.\n\n",
                "# Errors\n\nReturns an error for an unknown locale.\n\n",
                "```\nuse laravel_rust_validation::rules::", stringify!($name), ";\n",
                "assert!(", stringify!($name), "::new().locale(\"nl\").is_ok());\n```"
            )]
            pub fn locale(self, locale: impl AsRef<str>) -> Result<Self, ValidationCoreError> {
                Ok(self.with_catalog(messages::catalog(locale.as_ref())?))
            }

            pub(crate) fn with_catalog(mut self, catalog: messages::Catalog) -> Self {
                self.message.set_catalog(catalog, $short);
                self
            }
        }

        impl ValidationRule for $name {
            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                let Some(value) = field.value.filter(|value| !value.is_null()) else {
                    return Ok(());
                };
                if $input(value).is_some_and(|value| value.is_empty() || ($valid)(self, field, value)) {
                    Ok(())
                } else {
                    Err(self.message.reject(field, $short))
                }
            }
        }

        impl From<$name> for Rule {
            fn from(rule: $name) -> Self {
                Self::custom(rule)
            }
        }
    };
}

macro_rules! core_rule {
    ($name:ident, $php:literal, $short:literal, $input:ident) => {
        #[doc = concat!(
            "Laravel adapter for PHP `Intervention\\Validation\\Rules\\", $php, "`.\n\n",
            "```\nuse laravel::validation::Rule;\nuse laravel_rust_validation::rules::", stringify!($name), ";\n",
            "let _rule = Rule::from(", stringify!($name), "::new());\n```"
        )]
        #[derive(Clone, Debug, Default)]
        pub struct $name {
            core: core::$name,
            message: RuleMessage,
        }

        impl $name {
            #[doc = concat!(
                "Create the rule with PHP `", $php, "` defaults.\n\n",
                "```\nuse laravel_rust_validation::rules::", stringify!($name), ";\n",
                "let _rule = ", stringify!($name), "::new();\n```"
            )]
            #[must_use]
            pub fn new() -> Self {
                Self::default()
            }
        }

        laravel_rule!(
            $name,
            $php,
            $short,
            $input,
            |rule: &$name, _: &Field<'_>, value: &str| rule.core.is_valid(value)
        );
    };
}

core_rule!(
    AustrianInsuranceNumber,
    "AustrianInsuranceNumber",
    "austrianinsurancenumber",
    integer_text
);
core_rule!(Base64, "Base64", "base64", text);
core_rule!(Bic, "Bic", "bic", text);
core_rule!(CamelCase, "Camelcase", "camelcase", text);
core_rule!(Cidr, "Cidr", "cidr", text);
core_rule!(CountryCode, "CountryCode", "countrycode", integer_text);
core_rule!(CreditCard, "Creditcard", "creditcard", integer_text);
core_rule!(CurrencyCode, "CurrencyCode", "currencycode", integer_text);
core_rule!(DataUri, "DataUri", "datauri", text);
core_rule!(DomainName, "Domainname", "domainname", text);
core_rule!(Ean, "Ean", "ean", integer_text);
core_rule!(Grid, "Grid", "grid", text);
core_rule!(Gtin, "Gtin", "gtin", integer_text);
core_rule!(
    HexadecimalColor,
    "Hexadecimalcolor",
    "hexadecimalcolor",
    integer_text
);
core_rule!(HslColor, "Hslcolor", "hslcolor", text);
core_rule!(HsvColor, "Hsvcolor", "hsvcolor", text);
core_rule!(HtmlClean, "Htmlclean", "htmlclean", text);
core_rule!(Iban, "Iban", "iban", text);
core_rule!(Imei, "Imei", "imei", integer_text);
core_rule!(Isbn, "Isbn", "isbn", integer_text);
core_rule!(Isin, "Isin", "isin", text);
core_rule!(Isrc, "Isrc", "isrc", text);
core_rule!(Issn, "Issn", "issn", integer_text);
core_rule!(Jwt, "Jwt", "jwt", text);
core_rule!(KebabCase, "Kebabcase", "kebabcase", integer_text);
core_rule!(LanguageCode, "LanguageCode", "languagecode", text);
core_rule!(LanguageTag, "LanguageTag", "languagetag", text);
core_rule!(Latitude, "Latitude", "latitude", integer_text);
core_rule!(LatLng, "LatLng", "latlng", text);
core_rule!(Longitude, "Longitude", "longitude", integer_text);
core_rule!(Lowercase, "Lowercase", "lowercase", text);
core_rule!(Luhn, "Luhn", "luhn", integer_text);
core_rule!(MimeType, "MimeType", "mimetype", text);
core_rule!(Semver, "Semver", "semver", text);
core_rule!(Slug, "Slug", "slug", integer_text);
core_rule!(SnakeCase, "Snakecase", "snakecase", integer_text);
core_rule!(TitleCase, "Titlecase", "titlecase", integer_text);
core_rule!(Ulid, "Ulid", "ulid", text);
core_rule!(Uppercase, "Uppercase", "uppercase", text);
core_rule!(Username, "Username", "username", integer_text);
core_rule!(Vin, "Vin", "vin", integer_text);

macro_rules! code_format {
    ($name:ident, $format:ident, $variant:ident, $example:literal) => {
        impl $name {
            #[doc = concat!(
                "Select the PHP `", stringify!($name), "` constructor format.\n\n",
                "```\nuse laravel_rust_validation::{", stringify!($name), ", ", stringify!($format), "};\n",
                "let _rule = ", stringify!($name), "::format(", stringify!($format), "::", stringify!($variant), ");\n```"
            )]
            #[must_use]
            pub fn format(format: $format) -> Self {
                Self {
                    core: core::$name::new(format),
                    message: RuleMessage::default(),
                }
            }

            #[doc = concat!(
                "Parse a PHP `", stringify!($name), "` constructor format.\n\n",
                "# Errors\n\nReturns an error if the format is unknown.\n\n",
                "```\nuse laravel_rust_validation::", stringify!($name), ";\n",
                "assert!(", stringify!($name), "::try_from_str(", stringify!($example), ").is_ok());\n```"
            )]
            pub fn try_from_str(format: &str) -> Result<Self, ValidationCoreError> {
                $format::try_from_str(format).map(Self::format)
            }
        }
    };
}

code_format!(CountryCode, CountryCodeFormat, Alpha2, "alpha2");
code_format!(CurrencyCode, CurrencyCodeFormat, Alpha, "alpha");

macro_rules! flag {
    ($rule:ident, $builder:ident, $php:literal, $example:literal) => {
        #[doc = concat!(
            "Set PHP `", stringify!($rule), "`'s `", $php, "` option.\n\n",
            "```\nuse laravel_rust_validation::", stringify!($rule), ";\n",
            "let _rule = ", stringify!($rule), "::new().", stringify!($builder), "(", stringify!($example), ");\n```"
        )]
        #[must_use]
        pub fn $builder(mut self, enabled: bool) -> Self {
            self.core = self.core.$builder(enabled);
            self
        }
    };
}

impl CountryCode {
    flag!(CountryCode, strict, "strict", false);
}

impl CurrencyCode {
    flag!(CurrencyCode, strict, "strict", false);
}

impl LanguageCode {
    flag!(LanguageCode, strict, "strict", false);
}

impl LanguageTag {
    /// Set PHP `LanguageTag`'s delimiter as literal text. Empty delimiters reject input.
    ///
    /// ```
    /// use laravel_rust_validation::LanguageTag;
    /// let _rule = LanguageTag::new().delimiter("_");
    /// ```
    #[must_use]
    pub fn delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.core = self.core.delimiter(delimiter);
        self
    }

    flag!(LanguageTag, allow_script, "allowScript", true);
    flag!(LanguageTag, allow_region, "allowRegion", false);
    flag!(LanguageTag, allow_variants, "allowVariants", true);
    flag!(LanguageTag, allow_extensions, "allowExtensions", true);
    flag!(LanguageTag, allow_private_use, "allowPrivateUse", true);
    flag!(LanguageTag, strict, "strict", false);
}

impl DataUri {
    /// Restrict media types, equivalent to PHP `DataUri`'s `media_types` constructor option.
    ///
    /// ```
    /// use laravel_rust_validation::DataUri;
    /// let _rule = DataUri::media_types(["image/png", "image/jpeg"]);
    /// ```
    pub fn media_types(types: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            core: core::DataUri::with_media_types(Some(types.into_iter().map(Into::into).collect())),
            message: RuleMessage::default(),
        }
    }
}

macro_rules! lengths {
    ($rule:ident, $php:literal, $example:literal) => {
        impl $rule {
            #[doc = concat!(
                        "Set the allowed lengths, equivalent to the PHP `", $php, "` constructor option.\n\n",
                        "```\nuse laravel_rust_validation::", stringify!($rule), ";\n",
                        "let _rule = ", stringify!($rule), "::lengths([", stringify!($example), "]);\n```"
                    )]
            pub fn lengths(lengths: impl IntoIterator<Item = usize>) -> Self {
                Self {
                    core: core::$rule::with_lengths(lengths.into_iter().collect::<Vec<_>>()),
                    message: RuleMessage::default(),
                }
            }
        }
    };
}

lengths!(Ean, "Ean", 8);
lengths!(Gtin, "Gtin", 12);
lengths!(HexadecimalColor, "Hexadecimalcolor", 6);
lengths!(Isbn, "Isbn", 13);

impl Isin {
    /// Return the digit sequence used by PHP `Isin::normalize` for the checksum.
    ///
    /// ```
    /// use laravel_rust_validation::Isin;
    /// assert_eq!(Isin::normalize("US0000000002"), "30280000000002");
    /// ```
    #[must_use]
    pub fn normalize(value: &str) -> String {
        core::Isin::normalize(value)
    }
}

impl Vin {
    /// Enable or disable PHP `Vin`'s optional check digit validation.
    ///
    /// ```
    /// use laravel_rust_validation::Vin;
    /// let _rule = Vin::new().check_digit(true);
    /// ```
    #[must_use]
    pub fn check_digit(mut self, enabled: bool) -> Self {
        self.core = core::Vin::with_check_digit(enabled);
        self
    }
}

#[derive(Clone, Debug)]
enum PostalCountries {
    Explicit(core::PostalCode),
    Reference(String),
}

/// Laravel adapter for PHP `Intervention\Validation\Rules\Postalcode`.
///
/// ```
/// use laravel::validation::Rule;
/// use laravel_rust_validation::PostalCode;
/// let _rule = Rule::from(PostalCode::reference("country"));
/// ```
#[derive(Clone, Debug)]
pub struct PostalCode {
    countries: PostalCountries,
    message: RuleMessage,
}

impl Default for PostalCode {
    fn default() -> Self {
        Self::new()
    }
}

impl PostalCode {
    /// Use the PHP `Postalcode` constructor's empty country list.
    ///
    /// ```
    /// use laravel_rust_validation::PostalCode;
    /// let _rule = PostalCode::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            countries: PostalCountries::Explicit(core::PostalCode::new()),
            message: RuleMessage::default(),
        }
    }

    /// Set allowed countries, equivalent to PHP `Postalcode::countrycode`.
    ///
    /// ```
    /// use laravel_rust_validation::PostalCode;
    /// let _rule = PostalCode::country_codes(["DE", "BE"]);
    /// ```
    pub fn country_codes(countries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            countries: PostalCountries::Explicit(core::PostalCode::new().country_codes(countries)),
            message: RuleMessage::default(),
        }
    }

    /// Read the country from another field, equivalent to PHP `Postalcode::reference`.
    ///
    /// ```
    /// use laravel_rust_validation::PostalCode;
    /// let _rule = PostalCode::reference("country");
    /// ```
    pub fn reference(field_name: impl Into<String>) -> Self {
        Self {
            countries: PostalCountries::Reference(field_name.into()),
            message: RuleMessage::default(),
        }
    }

    fn accepts(&self, field: &Field<'_>, value: &str) -> bool {
        match &self.countries {
            PostalCountries::Explicit(rule) => rule.is_valid(value),
            PostalCountries::Reference(name) => field
                .get(name)
                .and_then(InputValue::as_str)
                .is_some_and(|country| core::PostalCode::is_valid_for_country(value, country)),
        }
    }
}

laravel_rule!(
    PostalCode,
    "Postalcode",
    "postalcode",
    integer_text,
    PostalCode::accepts
);
