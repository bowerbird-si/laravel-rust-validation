# Troubleshooting

Common failure modes, error variants, and fixes when integrating `laravel-rust-validation` and `laravel-rust-validation-core`.

## `#[validate(ulid)]` or `#[validate(base64)]` runs Laravel's built-in rule

**Symptom:** A field with `#[validate(ulid)]`, `#[validate(base64)]`, `#[validate(lowercase)]`, or `#[validate(uppercase)]` behaves like Laravel for Rust's built-in validator instead of `intervention/validation`.

**Cause:** `#[validate(...)]` resolves bare lowercase identifiers against Laravel for Rust's built-in rule list before parsing custom Rust expressions.

**Fix:** Call the typed constructor from `rules` (for example `#[validate(rules::Ulid::new())]`) or use the prefixed alias (`#[validate(InterventionUlid::new())]`). For dynamic lookups, pass `"intervention:ulid"` to `RuleRegistry::rule`.

## `ValidationCoreError::InvalidFormat` from `CountryCode`, `CurrencyCode`, or `RuleRegistry::rule`

**Symptom:** Constructing a rule returns `Err(ValidationCoreError::InvalidFormat { rule, format })`.

**Cause:** An unrecognized format name or unparseable parameter was passed, such as `CountryCode::try_from_str("alpha4")` or `registry.rule("ean", &["abc"])`.

**Fix:** Use the typed `CountryCodeFormat` (`Alpha2`, `Alpha3`, `Numeric`) and `CurrencyCodeFormat` (`Alpha`, `Numeric`) enums when constructing rules in Rust, or validate external parameter strings before calling `RuleRegistry::rule`.

## `ValidationCoreError::UnknownRule` from `RuleRegistry::rule` or `rule_by_name`

**Symptom:** Runtime lookup returns `Err(ValidationCoreError::UnknownRule(name))`.

**Cause:** The name does not match any of the 42 PHP shortnames in `RULE_SHORTNAMES` (with or without the optional `intervention:` prefix). Note that `macaddress` has no rule class in `intervention/validation` v4.7.0.

**Fix:** Check `RuleRegistry::shortnames()` for supported names, and use Laravel for Rust's built-in `mac_address` rule for MAC addresses.

## `ValidationCoreError::UnknownLocale` from `.locale(...)` or `messages::catalog`

**Symptom:** Selecting a locale returns `Err(ValidationCoreError::UnknownLocale(locale))`.

**Cause:** Only the 11 locales bundled by `intervention/validation` v4.7.0 (`ar`, `bn`, `de`, `en`, `es`, `fa`, `fi`, `fr`, `id`, `nl`, `uk`) are built in.

**Fix:** Check `messages::locales()` or pass a custom template with `.message("...")` for other languages.

## `PostalCode::reference("country")` rejects valid postal codes

**Symptom:** A valid postal code fails validation when using `PostalCode::reference("country")`.

**Cause:** The referenced sibling field name does not match the serialized input key (for example after `#[serde(rename = "...")]`), the sibling field is missing or null, or the country code is not among the 103 supported postal-code patterns.

**Fix:** Pass the exact input field name that `Field::get` receives, validate the sibling field with `required` and `CountryCode::new()`, and verify the country is supported.

## `DataUri` rejects every value after setting media types

**Symptom:** `DataUri::media_types(Vec::<String>::new())` (or `DataUri::with_media_types(Some(vec![]))`) rejects all URIs, including `data:text/plain,hello`.

**Cause:** Matching PHP `intervention/validation` v4.7.0, `None` allows any valid media type (including omitted ones), whereas an explicit empty allowlist (`Some([])`) allows no media types.

**Fix:** Use `DataUri::new()` to allow any valid media type, or pass at least one allowed MIME type such as `["image/png", "image/jpeg"]`.

## Blank strings pass adapter rules unexpectedly

**Symptom:** An empty string `""` passes `#[validate(Bic::new())]`.

**Cause:** Laravel's validator treats missing, null, and empty values as absent for non-implicit rules, matching PHP Laravel's default behavior.

**Fix:** Combine the rule with `required`: `#[validate(required, Bic::new())]`.
