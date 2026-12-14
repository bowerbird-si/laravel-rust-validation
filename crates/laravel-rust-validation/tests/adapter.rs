//! Exercise Intervention rules through Laravel's typed and runtime validators.

use std::{collections::BTreeMap, sync::LazyLock};

use laravel::{
    Application,
    validation::{Rule, Rules, Validate, ValidationError},
};
use laravel_rust_validation::{
    Bic, CountryCode, CountryCodeFormat, CurrencyCode, DataUri, HexadecimalColor, HtmlClean, Iban,
    InterventionBase64, InterventionLowercase, InterventionUlid, InterventionUppercase, LanguageTag, Luhn,
    PostalCode, RuleRegistry, Semver, ValidationCoreError, ValidationServiceProvider, Vin, messages,
    rule_by_name, rules,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

static PROVIDER_CASES: LazyLock<Fixtures> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../conformance/fixtures/provider-and-translations.json"
    ))
    .unwrap_or_else(|error| panic!("invalid provider fixture: {error}"))
});

#[derive(Deserialize)]
struct Fixtures {
    cases: Vec<Fixture>,
}

#[derive(Deserialize)]
struct Fixture {
    id: String,
    #[serde(rename = "in")]
    input: Value,
    out: Value,
}

impl Fixtures {
    fn case(&self, id: &str) -> &Fixture {
        self.cases
            .iter()
            .find(|case| case.id == id)
            .unwrap_or_else(|| panic!("missing fixture {id}"))
    }
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        other => panic!("expected an object, got {other}"),
    }
}

fn errors(result: Result<(), ValidationError>) -> BTreeMap<String, Vec<String>> {
    match result {
        Err(ValidationError::Invalid(errors)) => errors
            .errors()
            .iter()
            .map(|(field, messages)| (field.to_owned(), messages.to_owned()))
            .collect(),
        other => panic!("expected validation errors, got {other:?}"),
    }
}

async fn validate(rule: Rule, value: impl Into<Value>) -> Result<(), ValidationError> {
    Rules::new()
        .field("value", [rule])
        .validate(&object(json!({"value": value.into()})))
        .await
}

async fn rejection(rule: Rule, value: impl Into<Value>) -> String {
    errors(validate(rule, value).await)["value"][0].clone()
}

#[laravel::input]
#[validate(anyone)]
struct TypedInput {
    #[validate(Bic::new())]
    bic: String,
    #[validate(Iban::new())]
    iban: String,
    #[validate(HexadecimalColor::lengths([6]))]
    color: String,
    #[validate(Semver::new())]
    version: String,
    #[validate(DataUri::media_types(["text/plain"]))]
    attachment: String,
    #[validate(CountryCode::format(CountryCodeFormat::Alpha3).strict(false))]
    country: String,
    #[validate(CurrencyCode::new().strict(false))]
    currency: String,
    #[validate(LanguageTag::new().delimiter("_").allow_script(true))]
    language: String,
    #[validate(Vin::new().check_digit(true))]
    vin: String,
    #[validate(HtmlClean::new())]
    notes: String,
    #[validate(rules::Base64::new())]
    base64: String,
    #[validate(rules::Ulid::new())]
    ulid: String,
    #[validate(rules::Lowercase::new())]
    lowercase: String,
    #[validate(rules::Uppercase::new())]
    uppercase: String,
}

#[tokio::test]
async fn typed_rules_validate_through_the_derive() {
    let valid = TypedInput {
        bic: "ABCDDE12".into(),
        iban: "DE36000000000000000000".into(),
        color: "#aabbcc".into(),
        version: "1.2.3-rc.1".into(),
        attachment: "data:text/plain;base64,SGVsbG8=".into(),
        country: "bel".into(),
        currency: "eur".into(),
        language: "zh_Hans_CN".into(),
        vin: "11111111111111111".into(),
        notes: "Plain text".into(),
        base64: "Zg==".into(),
        ulid: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        lowercase: "déjà vu".into(),
        uppercase: "DÉJÀ VU".into(),
    };
    assert!(Validate::validate(&valid).await.is_ok());

    let invalid = TypedInput {
        bic: "invalid".into(),
        iban: "DE36000000000000000001".into(),
        color: "#abc".into(),
        version: "v1.2".into(),
        attachment: "data:image/png;base64,SGVsbG8=".into(),
        country: "BE".into(),
        currency: "ZZZ".into(),
        language: "zh-Hans-CN".into(),
        vin: "11111111011111111".into(),
        notes: "<b>Text</b>".into(),
        base64: "Zg".into(),
        ulid: "81ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        lowercase: "Déjà vu".into(),
        uppercase: "Déjà vu".into(),
    };
    let failed = errors(Validate::validate(&invalid).await);
    assert_eq!(
        failed.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "attachment",
            "base64",
            "bic",
            "color",
            "country",
            "currency",
            "iban",
            "language",
            "lowercase",
            "notes",
            "ulid",
            "uppercase",
            "version",
            "vin",
        ]
    );
}

#[tokio::test]
async fn postal_code_reference_matches_php_fixtures() {
    let fixtures: Fixtures = serde_json::from_str(include_str!(
        "../../../conformance/fixtures/locale-and-postal.json"
    ))
    .unwrap();
    let cases: Vec<_> = fixtures
        .cases
        .iter()
        .filter(|case| case.id.starts_with("postalcode-ref-"))
        .collect();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let reference = case.input["options"]["reference"].as_str().unwrap();
        assert_eq!(reference, "country");
        let rules = Rules::new().field("postal_code", [Rule::from(PostalCode::reference(reference))]);
        let mut data = object(case.input["data"].clone());
        data.insert("postal_code".into(), case.input["value"].clone());
        assert_eq!(
            rules.validate(&data).await.is_ok(),
            case.out["valid"].as_bool().unwrap(),
            "{}",
            case.id
        );
    }
}

fn application(provider: ValidationServiceProvider) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(provider);
        })
        .create()
}

#[tokio::test]
async fn service_provider_registers_all_shortnames() {
    let app = application(ValidationServiceProvider::default());
    let registry = app.resolve::<RuleRegistry>().await;
    let case = PROVIDER_CASES.case("provider-registered-shortnames");
    assert_eq!(json!(registry.shortnames()), case.out["rules"]);
    assert_eq!(json!(registry.shortnames().len()), case.out["count"]);
    assert_eq!(case.out["provides"], json!(["validator"]));
    for shortname in registry.shortnames() {
        assert!(registry.rule(shortname, &[]).is_ok(), "{shortname}");
    }
    // Empty registry parameters select unrestricted DataUri::new(), whereas an explicit empty
    // typed allowlist rejects every URI.
    let unrestricted = Rules::new().field("uri", [registry.rule("datauri", &[]).unwrap()]);
    let empty_allowlist = Rules::new().field("uri", [Rule::from(DataUri::media_types(Vec::<String>::new()))]);
    let sample = object(json!({"uri": "data:text/plain,hello"}));
    assert!(unrestricted.validate(&sample).await.is_ok());
    assert!(empty_allowlist.validate(&sample).await.is_err());
}

#[tokio::test]
async fn unknown_rule_matches_php_exception() {
    let app = application(ValidationServiceProvider::new());
    let registry = app.resolve::<RuleRegistry>().await;
    let case = PROVIDER_CASES.case("provider-unknown-rule-throws");
    let name = case.input["rule"].as_str().unwrap();
    let error = registry.rule(name, &[]).unwrap_err();
    assert_eq!(error, ValidationCoreError::UnknownRule(name.into()));
    assert_eq!(json!(error.to_string()), case.out["message"]);
}

#[tokio::test]
async fn service_provider_uses_all_php_translation_catalogs() {
    let locales = &PROVIDER_CASES.case("translations-locales-list").out["locales"];
    assert_eq!(json!(messages::locales()), *locales);
    let english = &PROVIDER_CASES.case("translations-catalog-en").out["messages"];
    for locale in locales.as_array().unwrap() {
        let locale = locale.as_str().unwrap();
        let case = PROVIDER_CASES.case(&format!("translations-catalog-{locale}"));
        let catalog: BTreeMap<_, _> = messages::catalog(locale).unwrap().iter().copied().collect();
        assert_eq!(json!(catalog), case.out["messages"], "{locale}");

        let app = application(ValidationServiceProvider::new().locale(locale).unwrap());
        let registry = app.resolve::<RuleRegistry>().await;
        for &name in registry.shortnames() {
            let rule = registry.rule(name, &[]).unwrap();
            let template = case.out["messages"][name]
                .as_str()
                .or_else(|| english[name].as_str())
                .unwrap();
            assert_eq!(
                rejection(rule, true).await,
                template.replace(":attribute", "value"),
                "{locale}/{name}"
            );
        }
    }
}

#[tokio::test]
async fn namespaced_lookup_and_message_overrides() {
    for (name, alias, valid, invalid) in [
        (
            "intervention:base64",
            Rule::from(InterventionBase64::new()),
            "Zg==",
            "Zg",
        ),
        (
            "intervention:ulid",
            InterventionUlid::new().into(),
            "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "91ARZ3NDEKTSV4RRFFQ69G5FAV",
        ),
        (
            "intervention:lowercase",
            InterventionLowercase::new().into(),
            "déjà",
            "Déjà",
        ),
        (
            "intervention:uppercase",
            InterventionUppercase::new().into(),
            "DÉJÀ",
            "Déjà",
        ),
    ] {
        let rule = rule_by_name(&name.to_ascii_uppercase(), &[]).unwrap();
        assert!(validate(rule.clone(), valid).await.is_ok(), "{name}");
        let shortname = name.strip_prefix("intervention:").unwrap();
        let english = messages::default_en(shortname).unwrap();
        assert_eq!(
            rejection(rule, invalid).await,
            english.replace(":attribute", "value")
        );
        assert_eq!(
            rejection(alias, invalid).await,
            english.replace(":attribute", "value")
        );
    }

    let dutch = messages::for_rule("nl", "bic")
        .unwrap()
        .unwrap()
        .replace(":attribute", "value");
    assert_eq!(
        rejection(Bic::new().locale("nl").unwrap().into(), "bad").await,
        dutch
    );
    let custom = Bic::new().message("Check the :attribute.").locale("nl").unwrap();
    assert_eq!(rejection(custom.into(), "bad").await, "Check the value.");
    assert!(matches!(
        Bic::new().locale("none"),
        Err(ValidationCoreError::UnknownLocale(_))
    ));
    assert!(matches!(
        RuleRegistry::new().with_locale("none"),
        Err(ValidationCoreError::UnknownLocale(_))
    ));
    assert!(matches!(
        ValidationServiceProvider::new().locale("none"),
        Err(ValidationCoreError::UnknownLocale(_))
    ));
}

#[tokio::test]
async fn registry_parameters_work_with_runtime_rules() {
    let registry = RuleRegistry::new();
    let cases: &[(&str, &[&str], Value, Value)] = &[
        ("postalcode", &["DE", "BE"], json!(12345), json!(123)),
        ("ean", &["8"], json!(96385074), json!(4006381333931_i64)),
        ("gtin", &["12"], json!("012345678905"), json!(96385074)),
        ("isbn", &["13"], json!(9780306406157_i64), json!("0306406152")),
        ("hexadecimalcolor", &["6"], json!("#112233"), json!("#123")),
        (
            "datauri",
            &["text/plain"],
            json!("data:text/plain;base64,SGVsbG8="),
            json!("data:image/png;base64,SGVsbG8="),
        ),
        ("countrycode", &["alpha3", "false"], json!("bel"), json!("BE")),
        ("countrycode", &["numeric"], json!(276), json!(276.0)),
        ("currencycode", &["alpha", "false"], json!("eur"), json!("EU")),
        ("currencycode", &["numeric"], json!(978), json!(978.0)),
        ("languagecode", &["0"], json!("EN"), json!("unknown")),
        (
            "languagetag",
            &["_", "true", "1", "true", "1", "true", "false"],
            json!("EN_lATN_us_1996_u_ca_gregory_x_example"),
            json!("en-Latn-US"),
        ),
        (
            "vin",
            &["true"],
            json!("1M8GDM9AXKP042788"),
            json!("1M8GDM9A0KP042788"),
        ),
    ];
    for (name, parameters, valid, invalid) in cases {
        let rule = registry.rule(name, parameters).unwrap();
        assert!(validate(rule.clone(), valid.clone()).await.is_ok(), "{name}");
        assert!(validate(rule, invalid.clone()).await.is_err(), "{name}");
    }
    for (name, parameters) in [
        ("countrycode", &["alpha4"][..]),
        ("currencycode", &["unknown"]),
        ("ean", &["-1"]),
        ("vin", &["sometimes"]),
        ("bic", &["extra"]),
    ] {
        assert!(matches!(
            registry.rule(name, parameters),
            Err(ValidationCoreError::InvalidFormat { rule, .. }) if rule == name
        ));
    }
}

#[tokio::test]
async fn optional_and_numeric_inputs_follow_laravel_semantics() {
    for rule in [
        Rule::from(Iban::new()),
        HtmlClean::new().into(),
        Luhn::new().into(),
    ] {
        let optional = Rules::new().field("value", [rule.clone()]);
        let required = Rules::new().field("value", [Rule::required(), rule]);
        for input in [
            json!({}),
            json!({"value": null}),
            json!({"value": ""}),
            json!({"value": "  "}),
        ] {
            let input = object(input);
            assert!(optional.validate(&input).await.is_ok());
            assert!(required.validate(&input).await.is_err());
        }
    }
    assert!(validate(Luhn::new().into(), 446667651).await.is_ok());
    for invalid in [json!(true), json!([]), json!({}), json!(446667651.0)] {
        assert!(validate(Luhn::new().into(), invalid).await.is_err());
    }
    assert!(validate(HtmlClean::new().into(), 42).await.is_err());
}
