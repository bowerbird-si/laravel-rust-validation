//! Validate a supplier's payment and address details.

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
        iban: "BE68539007547034".into(),
        country: "BE".into(),
        postal_code: "1000".into(),
        supplier_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
    }
    .validate()
    .await?;

    Ok(())
}
