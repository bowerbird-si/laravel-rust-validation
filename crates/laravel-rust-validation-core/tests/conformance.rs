//! Conformance with the pinned intervention/validation PHP outputs.

use laravel_rust_validation_core::*;
use serde_json::{Value, json};

macro_rules! fixtures {
    ($name:literal) => {
        include_str!(concat!("../../../conformance/fixtures/", $name, ".json"))
    };
}

fn cases(group: &str, fixture: &str) -> Vec<Value> {
    let document: Value =
        serde_json::from_str(fixture).unwrap_or_else(|error| panic!("fixture group {group}: {error}"));
    document["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("fixture group {group}: missing cases"))
        .clone()
}

fn string<'a>(value: &'a Value, id: &str) -> &'a str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("fixture case {id}: expected string"))
}

fn bool_option(options: &Value, id: &str, name: &str, default: bool) -> bool {
    options.get(name).map_or(default, |value| {
        value
            .as_bool()
            .unwrap_or_else(|| panic!("fixture case {id}: expected bool option {name}"))
    })
}

fn list_option<'a>(options: &'a Value, id: &str, name: &str) -> Option<&'a [Value]> {
    options.get(name).map(|value| {
        value
            .as_array()
            .unwrap_or_else(|| panic!("fixture case {id}: expected list option {name}"))
            .as_slice()
    })
}

fn strings(options: &Value, id: &str, name: &str) -> Option<Vec<String>> {
    list_option(options, id, name).map(|items| items.iter().map(|item| string(item, id).to_owned()).collect())
}

fn lengths(options: &Value, id: &str) -> Option<Vec<usize>> {
    list_option(options, id, "lengths").map(|items| {
        items
            .iter()
            .map(|item| {
                item.as_u64()
                    .and_then(|length| usize::try_from(length).ok())
                    .unwrap_or_else(|| panic!("fixture case {id}: expected a supported length"))
            })
            .collect()
    })
}

fn build_rule(name: &str, options: &Value, id: &str) -> Result<Box<dyn RuleCheck>, ValidationCoreError> {
    let flag = |name, default| bool_option(options, id, name, default);
    let format = |default| options.get("format").map_or(default, |value| string(value, id));
    let rule: Box<dyn RuleCheck> = match name {
        "austrianinsurancenumber" => Box::new(AustrianInsuranceNumber),
        "base64" => Box::new(Base64),
        "bic" => Box::new(Bic),
        "camelcase" => Box::new(CamelCase),
        "cidr" => Box::new(Cidr),
        "countrycode" => Box::new(CountryCode::try_from_str(format("alpha2"))?.strict(flag("strict", true))),
        "creditcard" => Box::new(CreditCard),
        "currencycode" => Box::new(CurrencyCode::try_from_str(format("alpha"))?.strict(flag("strict", true))),
        "datauri" => Box::new(DataUri::with_media_types(strings(options, id, "media_types"))),
        "domainname" => Box::new(DomainName),
        "ean" => Box::new(lengths(options, id).map_or_else(Ean::new, Ean::with_lengths)),
        "grid" => Box::new(Grid),
        "gtin" => Box::new(lengths(options, id).map_or_else(Gtin::new, Gtin::with_lengths)),
        "hexadecimalcolor" => {
            Box::new(lengths(options, id).map_or_else(HexadecimalColor::new, HexadecimalColor::with_lengths))
        }
        "hslcolor" => Box::new(HslColor),
        "hsvcolor" => Box::new(HsvColor),
        "htmlclean" => Box::new(HtmlClean),
        "iban" => Box::new(Iban),
        "imei" => Box::new(Imei),
        "isbn" => Box::new(lengths(options, id).map_or_else(Isbn::new, Isbn::with_lengths)),
        "isin" => Box::new(Isin),
        "isrc" => Box::new(Isrc),
        "issn" => Box::new(Issn),
        "jwt" => Box::new(Jwt),
        "kebabcase" => Box::new(KebabCase),
        "languagecode" => Box::new(LanguageCode::new().strict(flag("strict", true))),
        "languagetag" => {
            let rule = LanguageTag::new()
                .allow_script(flag("allow_script", false))
                .allow_region(flag("allow_region", true))
                .allow_variants(flag("allow_variants", false))
                .allow_extensions(flag("allow_extensions", false))
                .allow_private_use(flag("allow_private_use", false))
                .strict(flag("strict", true));
            Box::new(if let Some(delimiter) = options.get("delimiter") {
                rule.delimiter(string(delimiter, id))
            } else {
                rule
            })
        }
        "latitude" => Box::new(Latitude),
        "latlng" => Box::new(LatLng),
        "longitude" => Box::new(Longitude),
        "lowercase" => Box::new(Lowercase),
        "luhn" => Box::new(Luhn),
        "mimetype" => Box::new(MimeType),
        "postalcode" => Box::new(
            PostalCode::new().country_codes(strings(options, id, "countrycodes").unwrap_or_default()),
        ),
        "semver" => Box::new(Semver),
        "slug" => Box::new(Slug),
        "snakecase" => Box::new(SnakeCase),
        "titlecase" => Box::new(TitleCase),
        "ulid" => Box::new(Ulid),
        "uppercase" => Box::new(Uppercase),
        "username" => Box::new(Username),
        "vin" => Box::new(Vin::with_check_digit(flag("check_digit", false))),
        _ => return Err(ValidationCoreError::UnknownRule(name.into())),
    };
    assert_eq!(rule.shortname(), name, "fixture case {id} failed");
    Ok(rule)
}

fn run_rule_fixtures(group: &str, fixture: &str) {
    for case in cases(group, fixture) {
        let id = string(&case["id"], group);
        let input = &case["in"];
        let expected = &case["out"];
        match string(&case["fn"], id) {
            "rule.is_valid" => {
                let name = string(&input["rule"], id);
                let options = &input["options"];
                let rule = build_rule(name, options, id)
                    .unwrap_or_else(|error| panic!("fixture case {id}: {error}"));
                let raw = &input["value"];
                let actual = if name == "htmlclean" && raw.is_null() {
                    HtmlClean.is_valid_opt(None)
                } else {
                    let integer;
                    let value = if raw.is_i64() || raw.is_u64() {
                        integer = raw.to_string();
                        &integer
                    } else {
                        string(raw, id)
                    };
                    if let Some(reference) = options.get("reference") {
                        // Only the explicit country lookup is in the core. The test supplies the sibling.
                        input["data"][string(reference, id)]
                            .as_str()
                            .is_some_and(|country| PostalCode::is_valid_for_country(value, country))
                    } else {
                        rule.is_valid(value)
                    }
                };
                assert_eq!(json!(actual), expected["valid"], "fixture case {id} failed");
                if let Some(error) = expected.get("error") {
                    assert!(
                        (name == "domainname" && raw == "" && error == "ValueError")
                            || (name == "postalcode"
                                && options.get("reference").is_some()
                                && error == "TypeError"),
                        "fixture case {id}: unexpected PHP error"
                    );
                }
            }
            "rule.construct_error" => {
                let name = string(&input["rule"], id);
                let options = &input["options"];
                let Err(error) = build_rule(name, options, id) else {
                    panic!("fixture case {id}: expected constructor error");
                };
                assert!(
                    matches!(&error, ValidationCoreError::InvalidFormat { rule, format, .. }
                    if *rule == name && format == string(&options["format"], id)),
                    "fixture case {id} failed"
                );
                assert_eq!(
                    json!({"error": "InvalidArgumentException", "message": error.to_string()}),
                    *expected,
                    "fixture case {id} failed"
                );
            }
            "isin.normalize" => {
                assert_eq!(
                    json!(Isin::normalize(string(&input["value"], id))),
                    expected["normalized"],
                    "fixture case {id} failed"
                );
            }
            unknown => panic!("fixture case {id}: unknown operation {unknown}"),
        }
    }
}

#[test]
fn identifiers_match_php_fixtures() {
    run_rule_fixtures("identifiers", fixtures!("identifiers"));
}

#[test]
fn network_and_formats_match_php_fixtures() {
    run_rule_fixtures("network-and-formats", fixtures!("network-and-formats"));
}

#[test]
fn colors_and_geo_match_php_fixtures() {
    run_rule_fixtures("colors-and-geo", fixtures!("colors-and-geo"));
}

#[test]
fn text_cases_match_php_fixtures() {
    run_rule_fixtures("text-cases", fixtures!("text-cases"));
}

#[test]
fn locale_and_postal_match_php_fixtures() {
    run_rule_fixtures("locale-and-postal", fixtures!("locale-and-postal"));
}

#[test]
fn translations_and_shortnames_match_php_fixtures() {
    let group = "provider-and-translations";
    for case in cases(group, fixtures!("provider-and-translations")) {
        let id = string(&case["id"], group);
        let expected = &case["out"];
        match string(&case["fn"], id) {
            "provider.shortnames" => {
                assert_eq!(
                    json!(RULE_SHORTNAMES),
                    expected["rules"],
                    "fixture case {id} failed"
                );
                assert_eq!(
                    json!(RULE_SHORTNAMES.len()),
                    expected["count"],
                    "fixture case {id} failed"
                );
                // The Laravel adapter will verify container registration and `provides`.
            }
            "provider.unknown_rule" => {
                let name = string(&case["in"]["rule"], id);
                let Err(error) = build_rule(name, &Value::Null, id) else {
                    panic!("fixture case {id}: expected unknown rule error");
                };
                assert_eq!(
                    error,
                    ValidationCoreError::UnknownRule(name.into()),
                    "fixture case {id} failed"
                );
                assert_eq!(
                    json!({
                        "error": "Intervention\\Validation\\Exceptions\\NotExistingRuleException",
                        "message": error.to_string()
                    }),
                    *expected,
                    "fixture case {id} failed"
                );
            }
            "translations.locales" => {
                assert_eq!(
                    json!(messages::locales()),
                    expected["locales"],
                    "fixture case {id} failed"
                );
            }
            "translations.catalog" => {
                let locale = string(&case["in"]["locale"], id);
                let catalog =
                    messages::catalog(locale).unwrap_or_else(|error| panic!("fixture case {id}: {error}"));
                let entries: serde_json::Map<String, Value> = catalog
                    .iter()
                    .map(|&(rule, message)| (rule.to_owned(), json!(message)))
                    .collect();
                assert_eq!(
                    json!({"locale": locale, "messages": entries}),
                    *expected,
                    "fixture case {id} failed"
                );
                for &rule in RULE_SHORTNAMES {
                    let message = messages::for_rule(locale, rule)
                        .unwrap_or_else(|error| panic!("fixture case {id}: {error}"));
                    assert_eq!(
                        message,
                        expected["messages"][rule].as_str(),
                        "fixture case {id} failed for {rule}"
                    );
                    if locale == "en" {
                        assert_eq!(
                            messages::default_en(rule),
                            message,
                            "fixture case {id} failed for {rule}"
                        );
                    }
                }
            }
            unknown => panic!("fixture case {id}: unknown operation {unknown}"),
        }
    }
}
