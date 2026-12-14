# Migrating from PHP

Side-by-side guide for moving `intervention/validation` v4.7.0 rules, string validators and localized messages from PHP Laravel to Laravel for Rust.

## Rule classes and attributes

In PHP Laravel, you pass rule instances or string shortnames to `Validator::make`:

```php
use Intervention\Validation\Rules\Bic;
use Intervention\Validation\Rules\Iban;
use Intervention\Validation\Rules\Postalcode;
use Intervention\Validation\Rules\Ulid;

$request->validate([
    'bic' => ['required', new Bic()],
    'iban' => ['required', new Iban()],
    'country' => ['required', 'string'],
    'postal_code' => ['required', Postalcode::reference('country')],
    'supplier_id' => ['required', new Ulid()],
]);
```

In Laravel for Rust, attach typed rules directly to your `#[laravel::input]` struct:

```rust
use laravel_rust_validation::{Bic, Iban, PostalCode, rules};

#[laravel::input]
#[validate(anyone)]
struct SupplierInput {
    #[validate(required, Bic::new())]
    bic: String,
    #[validate(required, Iban::new())]
    iban: String,
    #[validate(required)]
    country: String,
    #[validate(required, PostalCode::reference("country"))]
    postal_code: String,
    #[validate(required, rules::Ulid::new())]
    supplier_id: String,
}
```

## String rules and `ValidationServiceProvider`

PHP's `ValidationServiceProvider` calls `Validator::extend($shortname, ...)` globally so rules can be written as strings like `'iban'` or `'postalcode:DE,AT'`.

Laravel for Rust does not have a global string-rule registry on `Validator`. Instead:

- Use typed rules in `#[validate(...)]` for compile-time checked structs.
- Register `ValidationServiceProvider` and resolve dynamic names through `RuleRegistry::rule(name, parameters)` (or `rule_by_name`).

```rust
use laravel_rust_validation::RuleRegistry;

let registry = RuleRegistry::new();
let postal = registry.rule("postalcode", &["DE", "AT"])?;
let ulid = registry.rule("intervention:ulid", &[])?;
```

## PHP to Rust mapping

| PHP (`Intervention\Validation\...`) | Rust (`laravel_rust_validation::...`) |
| --- | --- |
| `Rules\AustrianInsuranceNumber` | `AustrianInsuranceNumber` |
| `Rules\Base64` | `rules::Base64` or `InterventionBase64` |
| `Rules\Bic` | `Bic` |
| `Rules\Camelcase` | `CamelCase` |
| `Rules\Cidr` | `Cidr` |
| `Rules\CountryCode($format, $strict)` | `CountryCode::format(...).strict(...)` / `CountryCode::try_from_str(...)` |
| `Rules\Creditcard` | `CreditCard` |
| `Rules\CurrencyCode($format, $strict)` | `CurrencyCode::format(...).strict(...)` / `CurrencyCode::try_from_str(...)` |
| `Rules\DataUri($media_types)` | `DataUri::media_types([...])` |
| `Rules\Domainname` | `DomainName` |
| `Rules\Ean($lengths)` | `Ean::lengths([...])` |
| `Rules\Grid` | `Grid` |
| `Rules\Gtin($lengths)` | `Gtin::lengths([...])` |
| `Rules\Hexadecimalcolor($lengths)` | `HexadecimalColor::lengths([...])` |
| `Rules\Hslcolor` | `HslColor` |
| `Rules\Hsvcolor` | `HsvColor` |
| `Rules\Htmlclean` | `HtmlClean` |
| `Rules\Iban` | `Iban` |
| `Rules\Imei` | `Imei` |
| `Rules\Isbn($lengths)` | `Isbn::lengths([...])` |
| `Rules\Isin` / `Isin::normalize($v)` | `Isin` / `Isin::normalize(v)` |
| `Rules\Isrc` | `Isrc` |
| `Rules\Issn` | `Issn` |
| `Rules\Jwt` | `Jwt` |
| `Rules\Kebabcase` | `KebabCase` |
| `Rules\LanguageCode($strict)` | `LanguageCode::new().strict(...)` |
| `Rules\LanguageTag(...)` | `LanguageTag::new().delimiter(...).allow_script(...)...` |
| `Rules\Latitude` | `Latitude` |
| `Rules\Longitude` | `Longitude` |
| `Rules\LatLng` | `LatLng` |
| `Rules\Lowercase` | `rules::Lowercase` or `InterventionLowercase` |
| `Rules\Luhn` | `Luhn` |
| `Rules\MimeType` | `MimeType` |
| `Rules\Postalcode::countrycode([...])` | `PostalCode::country_codes([...])` |
| `Rules\Postalcode::reference('country')` | `PostalCode::reference("country")` |
| `Rules\Semver` | `Semver` |
| `Rules\Slug` | `Slug` |
| `Rules\Snakecase` | `SnakeCase` |
| `Rules\Titlecase` | `TitleCase` |
| `Rules\Ulid` | `rules::Ulid` or `InterventionUlid` |
| `Rules\Uppercase` | `rules::Uppercase` or `InterventionUppercase` |
| `Rules\Username` | `Username` |
| `Rules\Vin($checkDigit)` | `Vin::new().check_digit(true)` |
| `Exceptions\NotExistingRuleException` | `ValidationCoreError::UnknownRule(String)` |
| `InvalidArgumentException` (format) | `ValidationCoreError::InvalidFormat { rule, format }` |
| `Laravel\ValidationServiceProvider` | `ValidationServiceProvider` |

## Deliberate differences from PHP

1. **No global string-rule extension (`provider.string_rule_registration`):** Laravel for Rust uses typed `ValidationRule` structs in `#[validate(...)]` and `RuleRegistry::rule` for runtime lookup instead of mutating a global string validator.
2. **Input size and character guards:** `Iban` rejects raw inputs longer than 1024 bytes and non-ASCII-alphanumeric characters other than spaces; `DomainName` rejects inputs longer than 4096 bytes, control characters, empty strings (where PHP 8.5 throws `ValueError`), and A-labels whose decoded Unicode contains control characters.
3. **Literal `LanguageTag` delimiters:** Delimiters are matched literally rather than interpolated into a regular expression.
4. **Strict `Longitude` and `LatLng` ending:** A stray trailing `)` is rejected instead of accepted.
5. **No `macaddress` rule class:** Upstream v4.7.0 keeps a legacy `macaddress` translation key in `src/lang/` without a rule class; use Laravel for Rust's built-in `mac_address` rule.

## Migration traps

- **Built-in rule shadowing:** Writing `#[validate(base64)]`, `#[validate(ulid)]`, `#[validate(lowercase)]`, or `#[validate(uppercase)]` runs Laravel for Rust's built-in rules, not `intervention/validation`'s. Use `rules::Ulid::new()` or `InterventionUlid::new()` when you need PHP `intervention/validation` parity.
- **Optional fields:** Like Laravel in PHP, adapter rules skip missing, null, and empty values. Add `required` to enforce presence.
- **Need deeper IBAN or card checks?** This port matches `intervention/validation` v4.7.0's validation rules. For full IBAN parsing, formatting, and national check digits see [laravel-rust-iban](https://oss.bowerbird.si/iban/); for card brand detection, expiry dates, and CVC checks see [laravel-rust-credit-card](https://oss.bowerbird.si/credit-card/).
