# Validation core threat model

## Trust boundaries

Applications pass untrusted UTF-8 field values to the rule checks. They supply rule options separately
from application configuration. Checks return a boolean and perform no logging, network requests or
filesystem access. A successful result describes the syntax or checksum the selected rule checks.
Applications are responsible for authorization, ownership checks and the policy of the destination
that receives the value.

## Input size and parsing cost

The rule matchers use direct scans and fixed-width comparisons. Their work is linear in input size
for a fixed configuration. Postal validation also depends on the number of configured countries, and
data URI validation depends on the configured media type list. Neither evaluates regular expressions.
Language tag delimiters are literal strings. Base64 checks the alphabet, padding and unused bits without
allocating decoded data. Identifier checksums accumulate bounded remainders for variable-length inputs.

IBAN rejects more than 1024 raw bytes before normalization. Domain names are limited to 4096 raw bytes
before UTS #46 conversion and checked against DNS length limits after conversion. The raw cap bounds
normalization work and memory even for Unicode inputs that map to shorter ASCII names. Other rules
generally scan the full field, and ISIN normalization can allocate up to twice its input size.
Applications should enforce their own request and field limits before validation, especially for bulk
input and data URI payloads.

## Output and token handling

- `HtmlClean` models whether PHP's `strip_tags` would change the value. Treat passing values as untrusted
  text and apply context-appropriate escaping when rendering them. Use a dedicated sanitizer for
  intentionally accepted HTML.
- `Jwt` checks the syntax of three encoded-looking segments. Before using claims, a separate JWT
  implementation must verify the signature, allowed algorithm, issuer, audience and time claims.
- `DataUri` validates the structure, optional declared media type allowlist, and the entire Base64 payload
  without truncating at newlines, preventing newline smuggling in WHATWG URL parsers. Media type declarations
  are supplied by the caller of the URI. Inspect decoded content independently and enforce decoded byte limits
  if the application decodes it. Avoid rendering untrusted data URIs in executable browser contexts.
- `Iban` enforces ASCII digits in the two international check-digit positions (`[2..4]`) in addition to the
  country length table and MOD 97-10 check, rejecting letters placed in check-digit positions.
- All syntax rules match the entire submitted string without PCRE's trailing-LF allowance, preventing trailing
  newline smuggling on tokens, handles, domains, and ISSN check characters.

## Sensitive identifiers and internationalized domains

`Iban`, `CreditCard` and `AustrianInsuranceNumber` carry no submitted value in their rule objects or
`Debug` output. Their checks return booleans. Typed configuration errors describe configuration and
should only receive rule names, locale names or format options. Avoid logging submitted identifiers,
including when attaching validation context in an adapter.

`DomainName` applies UTS #46 and validates DNS label syntax. Visually confusable names can still pass.
For trust decisions, compare canonical ASCII names against the application's trusted names. Domain
syntax conveys no ownership, reachability or permission to connect to the name.

The fuzz corpus uses synthetic text, example domains and synthetic identifier strings across six targets
(`parse_htmlclean`, `parse_datauri`, `parse_domainname`, `parse_languagetag`, `parse_iban`, and
`parse_all_rules`). `parse_all_rules` exercises all 42 rules and asserts security invariants against
control bytes, check-digit positions, Base64 newline smuggling, and trailing line feeds.
