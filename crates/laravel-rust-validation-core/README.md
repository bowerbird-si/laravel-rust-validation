# laravel-rust-validation-core

Framework-free validation rules and localized message catalogs for [`laravel-rust-validation`](https://github.com/bowerbird-si/laravel-rust-validation), the Rust port of [`intervention/validation`](https://github.com/Intervention/validation) v4.7.0.

Provides all 42 standalone `RuleCheck` validators (BIC, IBAN via `laravel-rust-iban-core`, credit card, Luhn, ISBN, EAN/GTIN, ISSN, ISRC, GRid, VIN, ULID, Base64, CIDR, data URI, IDNA domain name, HTML clean, JWT, MIME type, semver, hex/HSL/HSV colours, coordinates, casing rules, ISO country/currency/language codes, BCP 47 language tags, and 103-country postal codes) plus 11 bundled locale catalogs without depending on `laravel-rust` or Tokio.

## Quick start

```toml
[dependencies]
laravel-rust-validation-core = { git = "https://github.com/bowerbird-si/laravel-rust-validation" }
```

```rust
use laravel_rust_validation_core::{Bic, Iban, Isbn, RuleCheck, Semver};

assert!(Bic.is_valid("TESTBEBB"));
assert!(Iban.is_valid("DE36 0000 0000 0000 0000 00"));
assert!(Isbn::with_lengths([13]).is_valid("978-0-306-40615-7"));
assert!(Semver.is_valid("1.2.3-rc.1"));
```

MIT licensed, see [LICENSE](LICENSE) and [NOTICE](NOTICE).

Community package, not affiliated with Laravel.
