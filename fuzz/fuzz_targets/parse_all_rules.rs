#![no_main]

use laravel_rust_validation_core::{
    AustrianInsuranceNumber, Base64, Bic, CamelCase, Cidr, CountryCode, CountryCodeFormat,
    CreditCard, CurrencyCode, CurrencyCodeFormat, DataUri, DomainName, Ean, Grid, Gtin,
    HexadecimalColor, HslColor, HsvColor, HtmlClean, Iban, Imei, Isbn, Isin, Isrc, Issn, Jwt,
    KebabCase, LanguageCode, LanguageTag, LatLng, Latitude, Longitude, Lowercase, Luhn, MimeType,
    PostalCode, RuleCheck, Semver, Slug, SnakeCase, TitleCase, Ulid, Uppercase, Username, Vin,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(input) = std::str::from_utf8(data) else {
        return;
    };
    // Cap fuzz payload so quadratic/repeated-rule invocations stay fast per iteration.
    if input.len() > 8192 {
        return;
    }

    let _ = AustrianInsuranceNumber.is_valid(input);
    let _ = Base64.is_valid(input);
    let bic_ok = Bic.is_valid(input);
    let _ = CamelCase.is_valid(input);
    let _ = Cidr.is_valid(input);
    let _ = CountryCode::new(CountryCodeFormat::Alpha2).is_valid(input);
    let _ = CountryCode::new(CountryCodeFormat::Alpha3).strict(false).is_valid(input);
    let _ = CountryCode::new(CountryCodeFormat::Numeric).is_valid(input);
    let _ = CreditCard.is_valid(input);
    let _ = CurrencyCode::new(CurrencyCodeFormat::Alpha).is_valid(input);
    let _ = CurrencyCode::new(CurrencyCodeFormat::Numeric).strict(false).is_valid(input);
    let datauri_ok = DataUri::new().is_valid(input);
    let _ = DataUri::with_media_types(Some(vec!["image/png".into()])).is_valid(input);
    let domain_ok = DomainName.is_valid(input);
    let _ = Ean::new().is_valid(input);
    let _ = Ean::with_lengths([8]).is_valid(input);
    let _ = Grid.is_valid(input);
    let _ = Gtin::new().is_valid(input);
    let _ = Gtin::with_lengths([14]).is_valid(input);
    let _ = HexadecimalColor::new().is_valid(input);
    let _ = HexadecimalColor::with_lengths([6]).is_valid(input);
    let _ = HslColor.is_valid(input);
    let _ = HsvColor.is_valid(input);
    let html_ok = HtmlClean.is_valid(input);
    let iban_ok = Iban.is_valid(input);
    let _ = Imei.is_valid(input);
    let _ = Isbn::new().is_valid(input);
    let _ = Isbn::with_lengths([13]).is_valid(input);
    let _ = Isin.is_valid(input);
    let _ = Isrc.is_valid(input);
    let issn_ok = Issn.is_valid(input);
    let jwt_ok = Jwt.is_valid(input);
    let _ = KebabCase.is_valid(input);
    let _ = LanguageCode::new().is_valid(input);
    let _ = LanguageCode::new().strict(false).is_valid(input);
    let _ = LanguageTag::new()
        .allow_script(true)
        .allow_variants(true)
        .allow_extensions(true)
        .allow_private_use(true)
        .is_valid(input);
    let _ = Latitude.is_valid(input);
    let _ = Longitude.is_valid(input);
    let _ = LatLng.is_valid(input);
    let _ = Lowercase.is_valid(input);
    let _ = Luhn.is_valid(input);
    let _ = MimeType.is_valid(input);
    let _ = PostalCode::new().country_codes(["DE", "NL", "GB", "CA", "IE"]).is_valid(input);
    let semver_ok = Semver.is_valid(input);
    let slug_ok = Slug.is_valid(input);
    let _ = SnakeCase.is_valid(input);
    let _ = TitleCase.is_valid(input);
    let ulid_ok = Ulid.is_valid(input);
    let _ = Uppercase.is_valid(input);
    let username_ok = Username.is_valid(input);
    let vin_ok = Vin::with_check_digit(true).is_valid(input);

    // Security invariants:
    if domain_ok {
        assert!(!input.bytes().any(|b| b.is_ascii_control()));
    }
    if iban_ok {
        assert!(input.len() <= 1024);
        let stripped: String = input.chars().filter(|&c| c != ' ').collect();
        assert!(stripped.as_bytes()[2..4].iter().all(u8::is_ascii_digit));
    }
    if datauri_ok
        && let Some((header, payload)) = input.split_once(',')
        && header.ends_with(";base64")
    {
        assert!(!payload.contains('\n') && !payload.contains('\r'));
    }
    if html_ok {
        assert!(!input.as_bytes().contains(&0));
    }
    if bic_ok || issn_ok || jwt_ok || semver_ok || slug_ok || ulid_ok || username_ok || vin_ok {
        assert!(!input.ends_with('\n'));
    }
});
