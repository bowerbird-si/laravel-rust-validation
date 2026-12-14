# PHP conformance fixtures

This directory holds the PHP parity oracle for `intervention/validation` v4.7.0. `laravel-rust-validation` owns these fixtures (`source = "self"` in `parity.toml`); follower ports such as `laravel-go-validation` sync `conformance/fixtures/` directly at a pinned commit.

## Layout

- `php/`: Composer project pinning `intervention/validation` `4.7.0` and Illuminate `13.x`, plus `generate.php`.
- `cases/`: Deterministic, synthetic input cases grouped by domain (`*.json`).
- `fixtures/`: Generated PHP oracle outputs (`*.json`), one per case file, each carrying a `generated_by` provenance header with `format_version`, `php`, `icu`, and `packages`.

## Fixture count rule

`[fixtures] count` in `parity.toml` is the total number of entries across all `cases` arrays in `conformance/fixtures/*.json`.

## Case schema

Each `fixtures/<group>.json` contains:

```json
{
  "generated_by": {
    "generator": "conformance/php/generate.php",
    "format_version": 1,
    "php": "8.5.x",
    "icu": "76.1",
    "packages": {}
  },
  "group": "identifiers",
  "cases": [
    {
      "id": "bic-valid-8",
      "ability": "rule.bic",
      "fn": "rule.is_valid",
      "in": { "rule": "bic", "value": "TESTBEBB" },
      "out": { "valid": true }
    }
  ]
}
```

Supported `fn` values:

- `rule.is_valid`: constructs the named rule with `in.options` (optional), calls `setData(in.data)` for `postalcode` when `in.data` is present, and returns `{"valid": bool}`.
- `rule.construct_error`: constructs the named rule with invalid `in.options` and returns `{"error": class, "message": string}`.
- `isin.normalize`: calls `(new Isin())->normalize(in.value)` and returns `{"normalized": string}`.
- `provider.shortnames`: boots `ValidationServiceProvider` and returns sorted registered rule shortnames and `provides()`.
- `provider.unknown_rule`: invokes rule lookup for an unknown shortname and returns the exception class and message.
- `translations.locales`: lists all shipped translation locale directories.
- `translations.catalog`: returns the sorted message map from `src/lang/<locale>/validation.php`.

## Regenerating

Never edit files in `conformance/fixtures/` by hand. Regenerate them in the pinned PHP image:

```sh
scripts/kit parity regenerate
scripts/kit parity check
```
