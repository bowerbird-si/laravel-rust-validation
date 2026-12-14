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
2. **Service provider binding (`provider.provides_validator`):** `ValidationServiceProvider` registers `RuleRegistry` in the Laravel for Rust container rather than overriding the framework's `validator` binding.
3. **Null handling on adapter rules (`adapter.null_handling`):** In PHP Illuminate's validator, an explicitly submitted `null` fails a rule object such as `new Bic()` unless `nullable` is also present, and a `null` sibling field in `Postalcode::reference` throws `TypeError`. In Laravel for Rust, non-implicit adapter rules skip missing, `null`, and empty values (add `required` to reject them), and `PostalCode::reference` fails validation cleanly when the sibling field is `null` or not a string.
4. **Whole-string line endings (`rule.strict_line_endings`):** PHP PCRE's `$` anchor matches before one trailing `\n` (and `Issn` substitutes zero when the last byte is `\n`). Rust matches the entire string without allowing a trailing `\n`.
5. **Whole-payload `DataUri` Base64 validation (`rule.datauri.base64_newlines`):** PHP captures `;base64,` payloads only up to the first `\n`. Rust validates the entire Base64 payload after the comma and rejects embedded or trailing newlines.
6. **Strict `Iban` input and check digits (`rule.iban.strict_input`):** Rust caps raw input at 1024 bytes, rejects non-ASCII-alphanumeric characters other than spaces, and requires ASCII digits in positions 3 and 4 (the two international check digits).
7. **Strict `DomainName` input (`rule.domainname.strict_input`):** Rust returns `false` on empty strings (where PHP 8.5 throws `ValueError` in `idn_to_ascii`), caps raw input at 4096 bytes, rejects ASCII control characters, and rejects A-labels whose decoded Unicode contains control characters.
8. **Canonical `Cidr` masks (`rule.cidr.canonical_mask`):** Rust rejects signed integer masks such as `+8` or `-0` that PHP's `FILTER_VALIDATE_INT` accepts.
9. **Literal `LanguageTag` delimiters (`rule.languagetag.literal_delimiter`):** Delimiters are matched literally at subtag boundaries rather than interpolated into a regular expression.
10. **Strict `Longitude` and `LatLng` ending (`rule.longitude.strict_ending`):** A stray trailing `)` is rejected instead of accepted.
11. **No `macaddress` rule class:** Upstream v4.7.0 keeps a legacy `macaddress` translation key in `src/lang/` without a rule class; use Laravel for Rust's built-in `mac_address` rule.

## Migration traps

- **Built-in rule shadowing:** Writing `#[validate(base64)]`, `#[validate(ulid)]`, `#[validate(lowercase)]`, or `#[validate(uppercase)]` runs Laravel for Rust's built-in rules, not `intervention/validation`'s. Use `rules::Ulid::new()` or `InterventionUlid::new()` when you need PHP `intervention/validation` parity.
- **Explicit `null` values:** Add `required` on mandatory fields in Laravel for Rust because adapter rules skip explicit `null` by default (whereas PHP rules reject explicit `null` unless `nullable` is also present). Both PHP and Rust skip missing and blank values for non-implicit rules.
- **Need deeper IBAN or card checks?** This port matches `intervention/validation` v4.7.0's validation rules. For full IBAN parsing, formatting, and national check digits see [laravel-rust-iban](https://oss.bowerbird.si/iban/); for card brand detection, expiry dates, and CVC checks see [laravel-rust-credit-card](https://oss.bowerbird.si/credit-card/).
