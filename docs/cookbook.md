# Cookbook

Complete recipes for common validation workflows in Laravel for Rust and standalone Rust applications.

## Validate shipping addresses with a sibling country field

**Goal:** Validate a postal code against the country submitted in another field of the same form.

**Setup:** Depends on `laravel-rust` and `laravel-rust-validation`.

**Complete code:**

```rust
use laravel::validation::{Validate, ValidationError};
use laravel_rust_validation::{CountryCode, PostalCode};

#[laravel::input]
#[validate(anyone)]
struct ShippingAddress {
    #[validate(required, CountryCode::new())]
    country: String,
    #[validate(required, PostalCode::reference("country"))]
    postal_code: String,
}

async fn check_address(country: &str, postal_code: &str) -> Result<(), ValidationError> {
    ShippingAddress {
        country: country.into(),
        postal_code: postal_code.into(),
    }
    .validate()
    .await
}
```

**How it works and pitfalls:** `PostalCode::reference("country")` looks up `"country"` via `Field::get` at validation time and checks the postal code against that country's pattern (case-insensitively). If the referenced field is missing, null, or not in the 103-country table, validation fails closed. Pair `CountryCode::new()` on the sibling field so users receive a clear country-code error first.

## Build rules at runtime from configuration or schemas

**Goal:** Resolve validation rules dynamically by PHP shortname or `intervention:` prefix without colliding with Laravel's built-in rule names.

**Setup:** Register `ValidationServiceProvider` or construct `RuleRegistry` directly.

**Complete code:**

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_validation::{RuleRegistry, ValidationCoreError};
use serde_json::{Map, Value};

async fn validate_dynamic_form(
    input: &Map<String, Value>,
    locale: &str,
) -> Result<bool, ValidationCoreError> {
    let registry = RuleRegistry::new().with_locale(locale)?;

    let rules = Rules::new()
        .field(
            "postal_code",
            [Rule::required(), registry.rule("postalcode", &["BE", "NL"])?],
        )
        .field(
            "record_id",
            [Rule::required(), registry.rule("intervention:ulid", &[])?],
        )
        .field(
            "color",
            [registry.rule("hexadecimalcolor", &["6"])?],
        );

    Ok(rules.validate(input).await.is_ok())
}
```

**How it works and pitfalls:** `RuleRegistry::rule` accepts both bare PHP shortnames (`"postalcode"`) and namespaced names (`"intervention:ulid"`). Unknown rule names return `Err(ValidationCoreError::UnknownRule(name))`, and invalid parameters such as an unknown country-code format or non-integer length return `Err(ValidationCoreError::InvalidFormat { .. })`.

## Localize validation messages across bundled locales

**Goal:** Return error messages in the user's locale or replace the message template for one field.

**Setup:** Choose any of the 11 bundled locales (`ar`, `bn`, `de`, `en`, `es`, `fa`, `fi`, `fr`, `id`, `nl`, `uk`).

**Complete code:**

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_validation::{DataUri, Iban, ValidationCoreError};
use serde_json::{Map, json};

async fn validate_payout(iban: &str, avatar_uri: &str) -> Result<bool, ValidationCoreError> {
    let iban_rule = Iban::new().locale("nl")?;
    let avatar_rule = DataUri::media_types(["image/png", "image/jpeg"])
        .message("Upload a PNG or JPEG data URI for :attribute.");

    let rules = Rules::new()
        .field("iban", [Rule::required(), Rule::from(iban_rule)])
        .field("avatar", [Rule::from(avatar_rule)]);

    let input = Map::from_iter([
        ("iban".into(), json!(iban)),
        ("avatar".into(), json!(avatar_uri)),
    ]);

    Ok(rules.validate(&input).await.is_ok())
}
```

**How it works and pitfalls:** Always pair `Iban::new()` with `Rule::required()` on mandatory payout fields because Laravel skips non-implicit rules on blank values (including empty or NUL-only strings). `Iban` verifies country length, ASCII check digits, and MOD 97-10; for national BBAN structure and national check digits use [laravel-rust-iban](https://oss.bowerbird.si/iban/). `.locale(...)` returns `Err(ValidationCoreError::UnknownLocale)` when given an unsupported locale code so misconfigurations fail immediately rather than falling back silently. `.message(...)` replaces the template for that rule instance; Laravel expands `:attribute` when formatting errors.

## Validate identifiers in a framework-free worker or CLI

**Goal:** Check BICs, IBANs, ISBNs, VINs, and semantic versions without depending on `laravel-rust` or Tokio.

**Setup:** Depend only on `laravel-rust-validation-core`.

**Complete code:**

```rust
use laravel_rust_validation_core::{Bic, Iban, Isbn, RuleCheck, Semver, Vin};

fn check_batch() -> bool {
    let checks: [(&dyn RuleCheck, &str); 5] = [
        (&Bic, "TESTBEBB"),
        (&Iban, "DE36 0000 0000 0000 0000 00"),
        (&Isbn::with_lengths([13]), "978-0-306-40615-7"),
        (&Vin::with_check_digit(true), "11111111111111111"),
        (&Semver, "2.1.0-beta.1+exp.sha.5114f85"),
    ];

    checks.iter().all(|(rule, value)| rule.is_valid(value))
}
```

**How it works and pitfalls:** All core rules implement `RuleCheck`, so heterogeneous checks fit in a slice of `&dyn RuleCheck`. Remember that core rules evaluate borrowed `&str` values directly and do not skip empty strings the way Laravel's form validator does for optional fields.
