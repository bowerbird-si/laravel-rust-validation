//! Compiled verification for cookbook documentation recipes.

use laravel::validation::{Rule, Rules, Validate, ValidationError};
use laravel_rust_validation::{CountryCode, DataUri, Iban, PostalCode, RuleRegistry, ValidationCoreError};
use laravel_rust_validation_core::{Bic, Iban as CoreIban, Isbn, RuleCheck, Semver, Vin};
use serde_json::{Map, Value, json};

#[laravel::input]
#[validate(anyone)]
struct ShippingAddress {
    #[validate(required, CountryCode::new())]
    country: String,
    #[validate(required, PostalCode::reference("country"))]
    postal_code: String,
}

async fn check_address(country: &str, postal_code: &str) -> Result<(), ValidationError> {
    ShippingAddress {
        country: country.into(),
        postal_code: postal_code.into(),
    }
    .validate()
    .await
}

async fn validate_dynamic_form(
    input: &Map<String, Value>,
    locale: &str,
) -> Result<bool, ValidationCoreError> {
    let registry = RuleRegistry::new().with_locale(locale)?;

    let rules = Rules::new()
        .field(
            "postal_code",
            [Rule::required(), registry.rule("postalcode", &["BE", "NL"])?],
        )
        .field(
            "record_id",
            [Rule::required(), registry.rule("intervention:ulid", &[])?],
        )
        .field("color", [registry.rule("hexadecimalcolor", &["6"])?]);

    Ok(rules.validate(input).await.is_ok())
}

async fn validate_payout(iban: &str, avatar_uri: &str) -> Result<bool, ValidationCoreError> {
    let iban_rule = Iban::new().locale("nl")?;
    let avatar_rule = DataUri::media_types(["image/png", "image/jpeg"])
        .message("Upload a PNG or JPEG data URI for :attribute.");

    let rules = Rules::new()
        .field("iban", [Rule::required(), Rule::from(iban_rule)])
        .field("avatar", [Rule::from(avatar_rule)]);

    let input = Map::from_iter([("iban".into(), json!(iban)), ("avatar".into(), json!(avatar_uri))]);

    Ok(rules.validate(&input).await.is_ok())
}

#[tokio::test]
async fn cookbook_recipes_compile_and_pass() {
    assert!(check_address("BE", "1000").await.is_ok());
    assert!(check_address("BE", "12345").await.is_err());

    let input = Map::from_iter([
        ("postal_code".into(), json!("1000")),
        ("record_id".into(), json!("01ARZ3NDEKTSV4RRFFQ69G5FAV")),
        ("color".into(), json!("#112233")),
    ]);
    assert_eq!(validate_dynamic_form(&input, "en").await, Ok(true));

    assert_eq!(
        validate_payout("BE54000000000000", "data:image/png;base64,iVBORw0KGgo=").await,
        Ok(true)
    );
    assert_eq!(
        validate_payout("", "data:image/png;base64,iVBORw0KGgo=").await,
        Ok(false)
    );
    assert_eq!(
        validate_payout("BE54000000000000", "data:text/plain,hello").await,
        Ok(false)
    );

    let checks: [(&dyn RuleCheck, &str); 5] = [
        (&Bic, "TESTBEBB"),
        (&CoreIban, "DE36 0000 0000 0000 0000 00"),
        (&Isbn::with_lengths([13]), "978-0-306-40615-7"),
        (&Vin::with_check_digit(true), "11111111111111111"),
        (&Semver, "2.1.0-beta.1+exp.sha.5114f85"),
    ];
    assert!(checks.iter().all(|(rule, value)| rule.is_valid(value)));
}
