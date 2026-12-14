//! Framework-free validation rules from PHP's `intervention/validation`.
//!
//! ```
//! use laravel_rust_validation_core::{RuleCheck, Semver};
//!
//! assert!(Semver.is_valid("1.2.3-rc.1"));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Localized messages from PHP's `src/lang/*/validation.php`.
///
/// ```
/// assert!(laravel_rust_validation_core::messages::default_en("iban").is_some());
/// ```
pub mod messages;
/// Framework-free equivalents of PHP's `Intervention\Validation\Rules`.
///
/// ```
/// use laravel_rust_validation_core::{RuleCheck, rules::Bic};
/// assert!(Bic.is_valid("ABCDDE12"));
/// ```
pub mod rules;

pub use rules::*;

/// PHP `Rule::isValid` and `AbstractRule::shortname` for borrowed UTF-8 input.
///
/// ```
/// use laravel_rust_validation_core::{RuleCheck, Ulid};
/// let rule: &dyn RuleCheck = &Ulid;
/// assert_eq!(rule.shortname(), "ulid");
/// ```
pub trait RuleCheck {
    /// Validate a borrowed string, equivalent to PHP `Rule::isValid`.
    ///
    /// ```
    /// use laravel_rust_validation_core::{RuleCheck, Latitude};
    /// assert!(Latitude.is_valid("90.0"));
    /// ```
    fn is_valid(&self, value: &str) -> bool;

    /// Return the lowercased PHP class name, equivalent to `AbstractRule::shortname`.
    ///
    /// ```
    /// use laravel_rust_validation_core::{RuleCheck, Latitude};
    /// assert_eq!(Latitude.shortname(), "latitude");
    /// ```
    fn shortname(&self) -> &'static str;
}

/// Configuration errors from PHP rule constructors and service provider lookups.
///
/// ```
/// use laravel_rust_validation_core::{CountryCode, ValidationCoreError};
/// assert!(matches!(CountryCode::try_from_str("alpha4"), Err(ValidationCoreError::InvalidFormat { .. })));
/// ```
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ValidationCoreError {
    /// PHP `CountryCode` and `CurrencyCode` throw `InvalidArgumentException` for unknown formats.
    ///
    /// ```
    /// use laravel_rust_validation_core::{CurrencyCode, ValidationCoreError};
    /// assert!(matches!(CurrencyCode::try_from_str("other"), Err(ValidationCoreError::InvalidFormat { .. })));
    /// ```
    #[error("Invalid format.")]
    #[non_exhaustive]
    InvalidFormat {
        /// PHP class shortname of the rule receiving the format.
        ///
        /// ```
        /// use laravel_rust_validation_core::{CountryCode, ValidationCoreError};
        /// assert!(matches!(CountryCode::try_from_str("bad"),
        ///     Err(ValidationCoreError::InvalidFormat { rule: "countrycode", .. })));
        /// ```
        rule: &'static str,
        /// The unrecognized PHP constructor format argument.
        ///
        /// ```
        /// use laravel_rust_validation_core::{CountryCode, ValidationCoreError};
        /// assert!(matches!(CountryCode::try_from_str("bad"),
        ///     Err(ValidationCoreError::InvalidFormat { format, .. }) if format == "bad"));
        /// ```
        format: String,
    },
    /// PHP `NotExistingRuleException` for an unrecognized rule shortname.
    ///
    /// ```
    /// use laravel_rust_validation_core::ValidationCoreError;
    /// assert_eq!(ValidationCoreError::UnknownRule("other".into()).to_string(), "Rule other does not exist");
    /// ```
    #[error("Rule {0} does not exist")]
    UnknownRule(String),
    /// An unrecognized locale in PHP's bundled translation directory.
    ///
    /// ```
    /// use laravel_rust_validation_core::{messages, ValidationCoreError};
    /// assert!(matches!(messages::catalog("unknown"), Err(ValidationCoreError::UnknownLocale(_))));
    /// ```
    #[error("Unknown locale: {0}")]
    UnknownLocale(String),
}

impl ValidationCoreError {
    /// Report an invalid rule constructor argument, analogous to PHP's `InvalidArgumentException`.
    ///
    /// ```
    /// use laravel_rust_validation_core::ValidationCoreError;
    /// let error = ValidationCoreError::invalid_format("ean", "long");
    /// assert!(matches!(error, ValidationCoreError::InvalidFormat { rule: "ean", .. }));
    /// ```
    pub fn invalid_format(rule: &'static str, format: impl Into<String>) -> Self {
        Self::InvalidFormat {
            rule,
            format: format.into(),
        }
    }
}
