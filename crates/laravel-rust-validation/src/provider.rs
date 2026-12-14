use laravel::{container::Registrar, foundation::ServiceProvider, validation::Rule};

use crate::{RULE_SHORTNAMES, ValidationCoreError, messages, rules::*};

/// Register a [`RuleRegistry`] in the container, corresponding to PHP's `ValidationServiceProvider`.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_validation::ValidationServiceProvider;
///
/// let provider = ValidationServiceProvider::new().locale("nl")?;
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(provider);
/// });
/// # Ok::<(), laravel_rust_validation::ValidationCoreError>(())
/// ```
#[derive(Clone, Debug, Default)]
pub struct ValidationServiceProvider {
    registry: RuleRegistry,
}

impl ValidationServiceProvider {
    /// Create a provider with English messages from PHP's `src/lang/en/validation.php`.
    ///
    /// ```
    /// use laravel_rust_validation::ValidationServiceProvider;
    /// let _provider = ValidationServiceProvider::new();
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            registry: RuleRegistry::new(),
        }
    }

    /// Set the bundled PHP translation used by the registered rule factory.
    ///
    /// # Errors
    ///
    /// Returns an error if the locale has no bundled PHP catalog.
    ///
    /// ```
    /// use laravel_rust_validation::ValidationServiceProvider;
    /// assert!(ValidationServiceProvider::new().locale("nl").is_ok());
    /// ```
    pub fn locale(mut self, locale: &str) -> Result<Self, ValidationCoreError> {
        self.registry = self.registry.with_locale(locale)?;
        Ok(self)
    }
}

impl ServiceProvider for ValidationServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(self.registry.clone());
    }
}

/// Look up Intervention rules by shortname like PHP's `ValidationServiceProvider`.
///
/// ```
/// use laravel_rust_validation::RuleRegistry;
/// assert!(RuleRegistry::new().rule("intervention:iban", &[]).is_ok());
/// ```
#[derive(Clone, Debug, Default)]
pub struct RuleRegistry {
    catalog: Option<messages::Catalog>,
}

impl RuleRegistry {
    /// Create the registry with PHP's default English messages.
    ///
    /// ```
    /// use laravel_rust_validation::RuleRegistry;
    /// let _registry = RuleRegistry::new();
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self { catalog: None }
    }

    /// Select a bundled PHP message catalog. Rules with missing entries use English.
    ///
    /// # Errors
    ///
    /// Returns an error if the locale has no bundled PHP catalog.
    ///
    /// ```
    /// use laravel_rust_validation::RuleRegistry;
    /// assert!(RuleRegistry::new().with_locale("fr").is_ok());
    /// ```
    pub fn with_locale(mut self, locale: &str) -> Result<Self, ValidationCoreError> {
        self.catalog = Some(messages::catalog(locale)?);
        Ok(self)
    }

    /// List the sorted names from PHP's `ValidationServiceProvider::ruleShortnames`.
    ///
    /// ```
    /// use laravel_rust_validation::RuleRegistry;
    /// assert_eq!(RuleRegistry::new().shortnames().len(), 42);
    /// ```
    #[must_use]
    pub const fn shortnames(&self) -> &'static [&'static str] {
        RULE_SHORTNAMES
    }

    /// Construct a Laravel rule by PHP shortname, optionally prefixed with `intervention:`.
    ///
    /// Names are ASCII case-insensitive. Pass list options such as postal countries and EAN
    /// lengths as separate parameters. Country and currency accept a format followed by a strict
    /// flag. Language tags accept the delimiter followed by the PHP constructor's flags in order.
    /// Boolean flags accept `true`, `false`, `1`, or `0`.
    ///
    /// For `datauri`, an empty `parameters` slice selects the default unrestricted [`DataUri::new`]
    /// (matching PHP's `datauri` rule with no media-type parameter list). To enforce an explicit
    /// allowlist that rejects every URI when empty, construct [`DataUri::media_types`] directly.
    ///
    /// # Errors
    ///
    /// Returns `UnknownRule` for unknown shortnames and `InvalidFormat` for invalid parameters.
    ///
    /// ```
    /// use laravel::validation::Rules;
    /// use laravel_rust_validation::RuleRegistry;
    /// let rule = RuleRegistry::new().rule("intervention:postalcode", &["DE", "BE"])?;
    /// let _rules = Rules::new().field("postal_code", [rule]);
    /// # Ok::<(), laravel_rust_validation::ValidationCoreError>(())
    /// ```
    pub fn rule(&self, name: &str, parameters: &[&str]) -> Result<Rule, ValidationCoreError> {
        macro_rules! build {
            ($rule:expr) => {{
                let rule = $rule;
                Ok(match self.catalog {
                    Some(catalog) => rule.with_catalog(catalog).into(),
                    None => rule.into(),
                })
            }};
        }

        macro_rules! plain {
            ($rule:ident, $short:literal) => {{
                limit($short, parameters, 0)?;
                build!($rule::new())
            }};
        }

        macro_rules! with_lengths {
            ($rule:ident, $short:literal) => {{
                if parameters.is_empty() {
                    build!($rule::new())
                } else {
                    build!($rule::lengths(length_arguments($short, parameters)?))
                }
            }};
        }

        let lower = name.to_ascii_lowercase();
        match lower.strip_prefix("intervention:").unwrap_or(&lower) {
            "austrianinsurancenumber" => plain!(AustrianInsuranceNumber, "austrianinsurancenumber"),
            "base64" => plain!(Base64, "base64"),
            "bic" => plain!(Bic, "bic"),
            "camelcase" => plain!(CamelCase, "camelcase"),
            "cidr" => plain!(Cidr, "cidr"),
            "countrycode" => {
                limit("countrycode", parameters, 2)?;
                let format = parameters.first().copied().unwrap_or("alpha2");
                let strict = boolean("countrycode", parameters.get(1), true)?;
                build!(CountryCode::try_from_str(format)?.strict(strict))
            }
            "creditcard" => plain!(CreditCard, "creditcard"),
            "currencycode" => {
                limit("currencycode", parameters, 2)?;
                let format = parameters.first().copied().unwrap_or("alpha");
                let strict = boolean("currencycode", parameters.get(1), true)?;
                build!(CurrencyCode::try_from_str(format)?.strict(strict))
            }
            "datauri" if !parameters.is_empty() => {
                build!(DataUri::media_types(parameters.iter().copied()))
            }
            "datauri" => build!(DataUri::new()),
            "domainname" => plain!(DomainName, "domainname"),
            "ean" => with_lengths!(Ean, "ean"),
            "grid" => plain!(Grid, "grid"),
            "gtin" => with_lengths!(Gtin, "gtin"),
            "hexadecimalcolor" => with_lengths!(HexadecimalColor, "hexadecimalcolor"),
            "hslcolor" => plain!(HslColor, "hslcolor"),
            "hsvcolor" => plain!(HsvColor, "hsvcolor"),
            "htmlclean" => plain!(HtmlClean, "htmlclean"),
            "iban" => plain!(Iban, "iban"),
            "imei" => plain!(Imei, "imei"),
            "isbn" => with_lengths!(Isbn, "isbn"),
            "isin" => plain!(Isin, "isin"),
            "isrc" => plain!(Isrc, "isrc"),
            "issn" => plain!(Issn, "issn"),
            "jwt" => plain!(Jwt, "jwt"),
            "kebabcase" => plain!(KebabCase, "kebabcase"),
            "languagecode" => {
                limit("languagecode", parameters, 1)?;
                build!(LanguageCode::new().strict(boolean("languagecode", parameters.first(), true)?))
            }
            "languagetag" => build!(language_tag(parameters)?),
            "latitude" => plain!(Latitude, "latitude"),
            "latlng" => plain!(LatLng, "latlng"),
            "longitude" => plain!(Longitude, "longitude"),
            "lowercase" => plain!(Lowercase, "lowercase"),
            "luhn" => plain!(Luhn, "luhn"),
            "mimetype" => plain!(MimeType, "mimetype"),
            "postalcode" => build!(PostalCode::country_codes(parameters.iter().copied())),
            "semver" => plain!(Semver, "semver"),
            "slug" => plain!(Slug, "slug"),
            "snakecase" => plain!(SnakeCase, "snakecase"),
            "titlecase" => plain!(TitleCase, "titlecase"),
            "ulid" => plain!(Ulid, "ulid"),
            "uppercase" => plain!(Uppercase, "uppercase"),
            "username" => plain!(Username, "username"),
            "vin" => {
                limit("vin", parameters, 1)?;
                build!(Vin::new().check_digit(boolean("vin", parameters.first(), false)?))
            }
            _ => Err(ValidationCoreError::UnknownRule(name.into())),
        }
    }
}

fn language_tag(parameters: &[&str]) -> Result<LanguageTag, ValidationCoreError> {
    let name = "languagetag";
    limit(name, parameters, 7)?;
    let Some(&delimiter) = parameters.first() else {
        return Ok(LanguageTag::new());
    };
    if delimiter.is_empty() {
        return Err(ValidationCoreError::invalid_format(name, delimiter));
    }
    Ok(LanguageTag::new()
        .delimiter(delimiter)
        .allow_script(boolean(name, parameters.get(1), false)?)
        .allow_region(boolean(name, parameters.get(2), true)?)
        .allow_variants(boolean(name, parameters.get(3), false)?)
        .allow_extensions(boolean(name, parameters.get(4), false)?)
        .allow_private_use(boolean(name, parameters.get(5), false)?)
        .strict(boolean(name, parameters.get(6), true)?))
}

fn length_arguments(name: &'static str, parameters: &[&str]) -> Result<Vec<usize>, ValidationCoreError> {
    parameters
        .iter()
        .map(|&value| {
            value
                .parse()
                .map_err(|_| ValidationCoreError::invalid_format(name, value))
        })
        .collect()
}

fn boolean(name: &'static str, value: Option<&&str>, default: bool) -> Result<bool, ValidationCoreError> {
    match value.copied() {
        None => Ok(default),
        Some("true" | "1") => Ok(true),
        Some("false" | "0") => Ok(false),
        Some(value) => Err(ValidationCoreError::invalid_format(name, value)),
    }
}

fn limit(name: &'static str, parameters: &[&str], max: usize) -> Result<(), ValidationCoreError> {
    if let Some(&extra) = parameters.get(max) {
        return Err(ValidationCoreError::invalid_format(name, extra));
    }
    Ok(())
}

/// Look up a rule with English messages, like PHP's `ValidationServiceProvider::interventionRule`.
///
/// # Errors
///
/// Returns `UnknownRule` for unknown shortnames and `InvalidFormat` for invalid parameters.
///
/// ```
/// use laravel_rust_validation::rule_by_name;
/// assert!(rule_by_name("intervention:ean", &["13"]).is_ok());
/// ```
pub fn rule_by_name(name: &str, parameters: &[&str]) -> Result<Rule, ValidationCoreError> {
    RuleRegistry::new().rule(name, parameters)
}
