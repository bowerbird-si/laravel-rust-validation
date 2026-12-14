# Migrating from PHP

This page lists each intervention/validation call and its Rust equivalent, for code moving from PHP.

| PHP | Rust |
| --- | --- |
| `new Rules\Bic()` | `Bic::new()` in `#[validate(...)]` |
| `Rules\Postalcode::reference('country')` | `PostalCode::reference("country")` |
| String rule registration with `ValidationServiceProvider` | Add `ValidationServiceProvider` to register a `RuleRegistry`. Use `registry.rule("intervention:bic", &[])` to build a typed rule for `Rules::field`. |
