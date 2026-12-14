# Getting started

Install `laravel-rust-validation` for Laravel for Rust 0.3 or `laravel-rust-validation-core` for framework-free Rust code, register the provider, and attach typed rules to request structs.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- Laravel for Rust `0.3` when using the `laravel-rust-validation` adapter crate.

## Installation

Add the Laravel adapter to your application:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-validation = { git = "https://github.com/bowerbird-si/laravel-rust-validation" }
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

If you only need framework-free validation without Laravel for Rust, add the core crate instead:

```toml
[dependencies]
laravel-rust-validation-core = { git = "https://github.com/bowerbird-si/laravel-rust-validation" }
```

## Validate a Laravel input struct

Register `ValidationServiceProvider` on your application when you want `RuleRegistry` in the container, and attach typed rules directly inside `#[validate(...)]`:

```rust
use laravel::{
    Application,
    validation::{Validate, ValidationError},
};
use laravel_rust_validation::{Bic, Iban, PostalCode, ValidationServiceProvider, rules};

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

#[tokio::main]
async fn main() -> Result<(), ValidationError> {
    let _app = Application::configure().with_providers(|providers| {
        providers.add(ValidationServiceProvider::new());
    });

    SupplierInput {
        bic: "TESTBEBB".into(),
        iban: "BE54000000000000".into(),
        country: "BE".into(),
        postal_code: "1000".into(),
        supplier_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
    }
    .validate()
    .await?;

    Ok(())
}
```

## Use the core crate without Laravel

`laravel-rust-validation-core` works in any synchronous Rust binary, worker, or library through the `RuleCheck` trait:

```rust
use laravel_rust_validation_core::{Bic, CountryCode, RuleCheck, Semver};

assert!(Bic.is_valid("TESTBEBB"));
assert!(Semver.is_valid("1.2.3-rc.1"));
assert!(CountryCode::new().is_valid("BE"));
```

## Next steps

- Check every rule and builder option in the [Rules reference](rules.md).
- See full handler, registry and localization examples in the [Cookbook](cookbook.md).
- Coming from PHP? Read [Migrating from PHP](migrating-from-php.md).
