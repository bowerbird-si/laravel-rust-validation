use crate::ValidationCoreError;

mod catalogs;

/// Sorted PHP `validation.php` entries as rule shortname and message pairs.
///
/// ```
/// use laravel_rust_validation_core::messages::{Catalog, catalog};
/// let english: Catalog = catalog("en")?;
/// assert!(english.iter().any(|(rule, _)| *rule == "iban"));
/// # Ok::<(), laravel_rust_validation_core::ValidationCoreError>(())
/// ```
pub type Catalog = &'static [(&'static str, &'static str)];

const CATALOGS: &[(&str, Catalog)] = &[
    ("ar", catalogs::AR),
    ("bn", catalogs::BN),
    ("de", catalogs::DE),
    ("en", catalogs::EN),
    ("es", catalogs::ES),
    ("fa", catalogs::FA),
    ("fi", catalogs::FI),
    ("fr", catalogs::FR),
    ("id", catalogs::ID),
    ("nl", catalogs::NL),
    ("uk", catalogs::UK),
];

/// List the bundled locale directories under PHP's `src/lang`.
///
/// ```
/// assert_eq!(laravel_rust_validation_core::messages::locales().len(), 11);
/// ```
pub const fn locales() -> &'static [&'static str] {
    &["ar", "bn", "de", "en", "es", "fa", "fi", "fr", "id", "nl", "uk"]
}

/// Load the entries of a bundled PHP message catalog by its exact locale name.
///
/// ```
/// use laravel_rust_validation_core::messages::catalog;
/// assert!(catalog("nl").is_ok());
/// ```
pub fn catalog(locale: &str) -> Result<Catalog, ValidationCoreError> {
    CATALOGS
        .binary_search_by_key(&locale, |(key, _)| key)
        .map(|index| CATALOGS[index].1)
        .map_err(|_| ValidationCoreError::UnknownLocale(locale.into()))
}

/// Look up the PHP `validation::<shortname>` catalog entry without locale fallback.
///
/// ```
/// use laravel_rust_validation_core::messages;
/// assert_eq!(messages::for_rule("ar", "austrianinsurancenumber")?, None);
/// # Ok::<(), laravel_rust_validation_core::ValidationCoreError>(())
/// ```
pub fn for_rule(locale: &str, shortname: &str) -> Result<Option<&'static str>, ValidationCoreError> {
    Ok(lookup(catalog(locale)?, shortname))
}

/// Look up a rule in PHP's `src/lang/en/validation.php` catalog.
///
/// ```
/// use laravel_rust_validation_core::messages;
/// assert!(messages::default_en("iban").is_some_and(|s| s.contains(":attribute")));
/// ```
pub fn default_en(shortname: &str) -> Option<&'static str> {
    lookup(catalogs::EN, shortname)
}

fn lookup(catalog: Catalog, shortname: &str) -> Option<&'static str> {
    catalog
        .binary_search_by_key(&shortname, |(key, _)| key)
        .ok()
        .map(|index| catalog[index].1)
}
