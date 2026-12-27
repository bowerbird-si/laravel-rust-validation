# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) with the `0.x` rule in `STANDARDS.md`
(minor for breaking changes, patch for compatible features and fixes).

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5). `laravel-rust-validation-core` uses `laravel-rust-iban-core` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).
- **Breaking:** `laravel-rust-validation-core` uses `laravel-rust-iban-core` 0.5 (was 0.4). The source of that crate is the same in both releases.

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = { version = "0.5", default-features = false }
laravel-rust-validation = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = { version = "0.7", default-features = false }
laravel-rust-validation = "0.4"
```

If you use only `laravel-rust-validation-core`, update it to `"0.4"`.

## [0.3.0] - 2026-12-24

Requires `laravel-rust` 0.5 (was 0.4). `laravel-rust-validation-core` uses `laravel-rust-iban-core` 0.4 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).
- **Breaking:** `laravel-rust-validation-core` uses `laravel-rust-iban-core` 0.4 (was 0.2). Only the manifest and a licence file of that crate changed in between.

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The README's status line says the package is released. The install lines and requirement lines in `README.md` and the guides name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = { version = "0.4", default-features = false }
laravel-rust-validation = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = { version = "0.5", default-features = false }
laravel-rust-validation = "0.3"
```

If you use only `laravel-rust-validation-core`, update it to `"0.3"`.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).
- Framework 0.4 compatibility: fix: migrate InputValue pattern matches to accessor methods.

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-validation = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-validation = "0.2"
```

If you use only `laravel-rust-validation-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-14

### Added

- Framework-free `laravel-rust-validation-core` crate implementing all 42 `intervention/validation` v4.7.0 rules (`AustrianInsuranceNumber`, `Base64`, `Bic`, `CamelCase`, `Cidr`, `CountryCode`, `CreditCard`, `CurrencyCode`, `DataUri`, `DomainName`, `Ean`, `Grid`, `Gtin`, `HexadecimalColor`, `HslColor`, `HsvColor`, `HtmlClean`, `Iban`, `Imei`, `Isbn`, `Isin` with `Isin::normalize`, `Isrc`, `Issn`, `Jwt`, `KebabCase`, `LanguageCode`, `LanguageTag`, `Latitude`, `LatLng`, `Longitude`, `Lowercase`, `Luhn`, `MimeType`, `PostalCode` covering 103 countries, `Semver`, `Slug`, `SnakeCase`, `TitleCase`, `Ulid`, `Uppercase`, `Username`, and `Vin`).
- IBAN validation reusing `laravel-rust-iban-core` for the 89 standard country lengths and MOD 97-10 calculation, plus the 22 experimental IBAN country lengths from upstream.
- All 11 bundled locale message catalogs (`ar`, `bn`, `de`, `en`, `es`, `fa`, `fi`, `fr`, `id`, `nl`, `uk`).
- `laravel-rust-validation` adapter crate for Laravel for Rust 0.3 with typed `ValidationRule` structs in `rules::*`, collision-safe `Intervention*` aliases for rules overlapping Laravel built-ins (`Base64`, `Ulid`, `Lowercase`, `Uppercase`), sibling-field `PostalCode::reference`, `ValidationServiceProvider`, and `RuleRegistry` / `rule_by_name` supporting bare PHP shortnames and `intervention:<name>` prefixes.
- Shared PHP conformance oracle (447 synthetic fixtures generated in the pinned PHP 8.5 image), threat model (`design/threat-model.md`), six libFuzzer targets with committed synthetic seeds, and user documentation in `docs/`.
