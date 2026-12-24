# Rules reference

Every rule from `intervention/validation` v4.7.0 is available as a framework-free `RuleCheck` type in `laravel-rust-validation-core` and a Laravel `ValidationRule` wrapper in `laravel-rust-validation::rules`.

## Avoiding clashes with Laravel built-ins

Laravel for Rust `0.5` ships built-in `#[validate(...)]` rules named `base64`, `ulid`, `lowercase`, `uppercase`, and `hex_color`. Writing bare `#[validate(ulid)]` invokes Laravel's built-in rule.

To invoke the `intervention/validation` implementation instead:

- Import `laravel_rust_validation::rules` and write `rules::Base64::new()`, `rules::Ulid::new()`, `rules::Lowercase::new()`, or `rules::Uppercase::new()`.
- Or import the prefixed top-level aliases `InterventionBase64`, `InterventionUlid`, `InterventionLowercase`, and `InterventionUppercase`.
- When resolving rules dynamically through `RuleRegistry::rule` or `rule_by_name`, either the PHP shortname (`"ulid"`) or the namespaced form (`"intervention:ulid"`) works.

The adapter does not re-export any type named `Rule` or `ValidationRule`, so wildcard imports from `laravel::validation::*` never conflict.

## Identifier and checksum rules

| Rust type (`rules::*`) | PHP shortname | Options | Notes |
| --- | --- | --- | --- |
| `AustrianInsuranceNumber` | `austrianinsurancenumber` | none | 10-digit Austrian social insurance number with mod-11 check digit |
| `Bic` | `bic` | none | 8- or 11-character ISO 9362 BIC, optional spaces |
| `CreditCard` | `creditcard` | none | 13–19 digits passing Luhn; see [laravel-rust-credit-card](https://oss.bowerbird.si/credit-card/) for brand, expiry and CVC checks |
| `Ean` | `ean` | `lengths([8, 13])` | GS1 EAN-8 and EAN-13 check digit |
| `Grid` | `grid` | none | Global Release Identifier v2.1 (ISO 7064 Mod 37, 36) |
| `Gtin` | `gtin` | `lengths([8, 12, 13, 14])` | GTIN-8, 12, 13 and 14 matching PHP v4.7.0 |
| `Iban` | `iban` | none | Reuses [laravel-rust-iban](https://oss.bowerbird.si/iban/) core registry (89 countries) and MOD 97-10 plus 22 partial IBAN countries; enforces ASCII check digits and caps raw input at 1024 bytes |
| `Imei` | `imei` | none | 15-digit IMEI passing Luhn |
| `Isbn` | `isbn` | `lengths([10, 13])` | ISBN-10 (`0-9`/`X`) and ISBN-13 (`978`/`979`) |
| `Isin` | `isin` | none | ISO 6166 ISIN check digit; exposes `Isin::normalize` |
| `Isrc` | `isrc` | none | 12-character ISO 3901 ISRC after stripping separators |
| `Issn` | `issn` | none | `NNNN-NNNC` ISSN with mod-11 check character |
| `Luhn` | `luhn` | none | Luhn mod-10 checksum on decimal digits |
| `Ulid` | `ulid` | none | 26-character Crockford Base32 ULID matching PHP's first-character check |
| `Vin` | `vin` | `check_digit(bool)` | 17-character ISO 3779 VIN, optional North American check digit |

## Network, encoding and structured formats

| Rust type (`rules::*`) | PHP shortname | Options | Notes |
| --- | --- | --- | --- |
| `Base64` | `base64` | none | Strict canonical standard Base64 with `=` padding |
| `Cidr` | `cidr` | none | IPv4 or IPv6 address with integer prefix `0..=32` |
| `DataUri` | `datauri` | `media_types([...])` | `data:` URI syntax, optional exact media-type allowlist, whole-payload Base64 check (no newline truncation). In `RuleRegistry::rule("datauri", &[])`, empty parameters select unrestricted `DataUri::new()`. |
| `DomainName` | `domainname` | none | UTS #46 IDNA conversion, label syntax, A-label decoding and TLD check |
| `HtmlClean` | `htmlclean` | none | Checks whether PHP `strip_tags` leaves text unchanged (not a sanitizer) |
| `Jwt` | `jwt` | none | Three Base64URL-shaped dot-separated segments (syntax only, no signature verification) |
| `MimeType` | `mimetype` | none | Recognized top-level media type and subtype token |
| `Semver` | `semver` | none | Semantic Versioning 2.0.0 (`MAJOR.MINOR.PATCH[-pre][+build]`) |

## Colour and geographic coordinates

| Rust type (`rules::*`) | PHP shortname | Options | Notes |
| --- | --- | --- | --- |
| `HexadecimalColor` | `hexadecimalcolor` | `lengths([3, 4, 6, 8])` | Optional leading `#` with allowed hex digit counts |
| `HslColor` | `hslcolor` | none | `hsl(h, s, l)` with `h` in `0..=360` and `s`, `l` in `0..=100` |
| `HsvColor` | `hsvcolor` | none | `hsv(...)` or `hsb(...)` with `h` in `0..=360` and `s`, `v` in `0..=100` |
| `Latitude` | `latitude` | none | Signed decimal latitude in `[-90, 90]` |
| `Longitude` | `longitude` | none | Signed decimal longitude in `[-180, 180]` |
| `LatLng` | `latlng` | none | Comma-separated latitude and longitude pair |

## Text casing and handles

| Rust type (`rules::*`) | PHP shortname | Options | Notes |
| --- | --- | --- | --- |
| `CamelCase` | `camelcase` | none | Unicode lower or upper camelCase words |
| `KebabCase` | `kebabcase` | none | Hyphen-separated Unicode lowercase words |
| `Lowercase` | `lowercase` | none | Full Unicode lowercase comparison |
| `Slug` | `slug` | none | ASCII alphanumeric segments joined by single hyphens |
| `SnakeCase` | `snakecase` | none | Underscore-separated Unicode lowercase words |
| `TitleCase` | `titlecase` | none | Space-separated words starting with Unicode uppercase or ASCII digit |
| `Uppercase` | `uppercase` | none | Full Unicode uppercase comparison |
| `Username` | `username` | none | ASCII letter start, alphanumeric with single `-` or `_` separators |

## Locale, currency and postal codes

| Rust type (`rules::*`) | PHP shortname | Options | Notes |
| --- | --- | --- | --- |
| `CountryCode` | `countrycode` | `format(Alpha2\|Alpha3\|Numeric)`, `strict(bool)` | ISO 3166-1 country codes (`try_from_str` validates string format names) |
| `CurrencyCode` | `currencycode` | `format(Alpha\|Numeric)`, `strict(bool)` | ISO 4217 currency codes (`try_from_str` validates string format names) |
| `LanguageCode` | `languagecode` | `strict(bool)` | ISO 639-1 two-letter language codes |
| `LanguageTag` | `languagetag` | `delimiter`, `allow_script`, `allow_region`, `allow_variants`, `allow_extensions`, `allow_private_use`, `strict` | BCP 47 style tags; delimiter is matched literally |
| `PostalCode` | `postalcode` | `country_codes([...])`, `reference("field")` | 103 country patterns (note: Dutch `NL` allows optional ASCII whitespace between digits and letters, matching PHP's `\s?`); `reference` reads a sibling field from `Field::get` |

Every rule validates the exact submitted string without allowing a trailing line feed.

## Messages and locales

Every adapter rule supports `.message("...")` to override its failure template and `.locale("nl")?` to load one of the 11 bundled upstream locales (`ar`, `bn`, `de`, `en`, `es`, `fa`, `fi`, `fr`, `id`, `nl`, `uk`). The core crate exposes the same catalogs through `messages::locales()`, `messages::catalog(locale)`, `messages::for_rule(locale, shortname)`, and `messages::default_en(shortname)`.
