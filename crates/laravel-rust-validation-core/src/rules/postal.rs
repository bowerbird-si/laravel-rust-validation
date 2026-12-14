// Source: intervention/validation 4.7.0 (MIT), src/Rules/Postalcode.php.

use super::{RuleCheck, before_final_lf, digits};

/// PHP `Intervention\Validation\Rules\Postalcode` with explicit country codes.
///
/// ```
/// use laravel_rust_validation_core::{PostalCode, RuleCheck};
/// assert!(PostalCode::new().country_codes(["BE"]).is_valid("1000"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct PostalCode {
    countries: Vec<String>,
}

impl PostalCode {
    /// Use the default empty country list from PHP `Postalcode::__construct`.
    ///
    /// ```
    /// use laravel_rust_validation_core::{PostalCode, RuleCheck};
    /// assert!(!PostalCode::new().is_valid("1000"));
    /// ```
    pub const fn new() -> Self {
        Self {
            countries: Vec::new(),
        }
    }

    /// Set explicit countries, equivalent to PHP `Postalcode::countrycode`.
    ///
    /// ```
    /// use laravel_rust_validation_core::{PostalCode, RuleCheck};
    /// assert!(PostalCode::new().country_codes(["DE", "BE"]).is_valid("1000"));
    /// ```
    pub fn country_codes(mut self, countries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.countries = countries.into_iter().map(Into::into).collect();
        self
    }

    /// Validate against a caller-supplied country, the pattern lookup in PHP `Postalcode::reference`.
    ///
    /// ```
    /// use laravel_rust_validation_core::PostalCode;
    /// assert!(PostalCode::is_valid_for_country("12345", "de"));
    /// ```
    pub fn is_valid_for_country(value: &str, country: &str) -> bool {
        let [first, second] = *country.as_bytes() else {
            return false;
        };
        postal(
            before_final_lf(value).as_bytes(),
            [first.to_ascii_lowercase(), second.to_ascii_lowercase()],
        )
    }
}

impl RuleCheck for PostalCode {
    fn is_valid(&self, value: &str) -> bool {
        self.countries
            .iter()
            .any(|country| Self::is_valid_for_country(value, country))
    }

    fn shortname(&self) -> &'static str {
        "postalcode"
    }
}

fn postal(value: &[u8], country: [u8; 2]) -> bool {
    let len = value.len();
    match &country {
        b"dz" | b"as" | b"ad" | b"de" | b"ba" | b"ic" | b"mp" | b"hr" | b"cu" | b"ee" | b"fi" | b"fr"
        | b"gf" | b"gp" | b"gu" | b"id" | b"it" | b"kr" | b"kv" | b"lt" | b"my" | b"mh" | b"mq" | b"yt"
        | b"fm" | b"mc" | b"me" | b"ma" | b"nc" | b"pk" | b"pw" | b"pr" | b"re" | b"sm" | b"rs" | b"es"
        | b"xy" | b"th" | b"tr" | b"ua" | b"us" | b"vi" => len == 5 && digits(value),
        b"fo" | b"is" | b"mg" | b"pg" => len == 3 && digits(value),
        b"cz" | b"gr" | b"sk" | b"se" => shape(value, b"ddd dd"),
        b"il" => matches!(len, 5 | 7) && digits(value),
        b"br" => matches!(len, 5 | 8) && digits(value) || shape(value, b"ddddd-ddd"),
        b"gg" | b"je" => shape(value, b"aad daa") || shape(value, b"aadd daa"),
        b"bn" => shape(value, b"aadddd"),
        b"jp" => shape(value, b"ddd-dddd"),
        b"nl" => shape(value, b"ddddaa") || shape(value, b"ddddwaa"),
        b"ar" | b"am" | b"au" | b"at" | b"bd" | b"be" | b"bg" | b"cy" | b"dk" | b"ge" | b"gl" | b"hu"
        | b"lv" | b"li" | b"lu" | b"mk" | b"md" | b"nz" | b"no" | b"ph" | b"si" | b"za" | b"ch" | b"tn" => {
            len == 4 && digits(value)
        }
        b"mv" | b"mx" => matches!(len, 4 | 5) && digits(value),
        b"mn" => matches!(len, 5 | 6) && digits(value),
        b"pl" => shape(value, b"dd-ddd"),
        b"pt" => len == 4 && digits(value) || shape(value, b"dddd-ddd"),
        b"by" | b"cn" | b"ec" | b"in" | b"kz" | b"kg" | b"ro" | b"ru" | b"sg" | b"tj" | b"zu" => {
            len == 6 && digits(value)
        }
        b"ca" => shape(value, b"ada da") || shape(value, b"ada dad"),
        b"az" => matches!(len, 4 | 6) && digits(value),
        b"sz" => shape(value, b"addd"),
        b"tw" => matches!(len, 3 | 5) && digits(value),
        b"gb" => [
            b"ad daa".as_slice(),
            b"add daa",
            b"ada daa",
            b"aad daa",
            b"aadd daa",
            b"aada daa",
        ]
        .iter()
        .any(|pattern| shape(value, pattern)),
        b"ie" => shape(value, b"ann nnnn"),
        _ => false,
    }
}

// Fixed-width postal shapes. a = ASCII letter, d = digit, n = alphanumeric,
// w = PCRE ASCII whitespace. Separators match literally.
fn shape(value: &[u8], shape: &[u8]) -> bool {
    value.len() == shape.len()
        && value.iter().zip(shape).all(|(&b, &slot)| match slot {
            b'a' => b.is_ascii_alphabetic(),
            b'd' => b.is_ascii_digit(),
            b'n' => b.is_ascii_alphanumeric(),
            b'w' => b.is_ascii_whitespace() || b == 0x0b,
            literal => b == literal,
        })
}
