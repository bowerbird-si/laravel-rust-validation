# Security

Trust boundaries, input limits, and responsibilities your application retains when using `laravel-rust-validation` and `laravel-rust-validation-core`.

For vulnerability reporting and supported release lines, see the [security policy](../SECURITY.md). Internal threat analysis lives in [design/threat-model.md](../design/threat-model.md).

## What this package enforces

- **Linear-time, non-backtracking checks:** All 42 rules use direct scans, fixed-width comparisons, and table lookups rather than backtracking regular expressions, avoiding regular-expression denial of service (ReDoS).
- **Bounded work on expensive normalizers:** `Iban` rejects raw inputs longer than 1024 bytes before normalization, and `DomainName` rejects raw inputs longer than 4096 bytes before UTS #46 conversion, as well as control characters and invalid A-labels.
- **Literal language-tag delimiters:** `LanguageTag` matches configured delimiters literally instead of compiling them into a regular expression.
- **No unsafe code and no network I/O:** Both crates compile with `#![forbid(unsafe_code)]`, make no network or filesystem calls, and perform no telemetry.
- **No secret echoing in errors or `Debug`:** Validation rules return booleans and never store submitted IBANs, credit card numbers, or insurance numbers in rule structs or error messages.

## What your application must still enforce

- **`HtmlClean` is not an XSS sanitizer:** `HtmlClean` only checks whether PHP's `strip_tags` would leave the text unchanged. Always apply context-appropriate HTML, attribute, or URL escaping when rendering user input, and use a dedicated HTML sanitizer when you accept markup.
- **`Jwt` checks syntax only:** `Jwt` verifies only that a string has three Base64URL-shaped segments separated by dots. It does not decode claims, verify signatures, restrict algorithms, or check `exp`, `nbf`, `iss`, or `aud`. Verify tokens with a dedicated JWT library before trusting any claim.
- **`DataUri` does not inspect decoded payloads:** Caller-supplied MIME types can be spoofed, and `data:text/html,...` or `data:image/svg+xml,...` can execute scripts in browsers. Restrict `DataUri::media_types(...)` to safe types, enforce field length limits before validation, and inspect decoded bytes independently before storing or serving them.
- **`DomainName` does not prevent homographs or SSRF:** UTS #46 accepts visually confusable internationalized domains and proves nothing about ownership or reachability. Compare canonical ASCII names against an allowlist and enforce network/IP egress controls before making outbound requests.
- **Request and field size limits:** Enforce HTTP body limits and `max_length(...)` rules on fields, especially before passing large strings to `Base64`, `DataUri`, `HtmlClean`, or `Isin::normalize`.
- **Sensitive identifier logging:** Do not log raw submitted IBANs, credit card PANs, or Austrian insurance numbers in application logs or audit trails.
