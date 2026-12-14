use super::{RuleCheck, digits};

unit_rule!(
    AustrianInsuranceNumber,
    "AustrianInsuranceNumber",
    "austrianinsurancenumber",
    "1237010180",
    austrian
);
unit_rule!(Bic, "Bic", "bic", "ABCDDE12", bic);
unit_rule!(
    CreditCard,
    "Creditcard",
    "creditcard",
    "0000000000000000",
    |value: &str| { (13..=19).contains(&value.len()) && luhn(value) }
);
unit_rule!(Grid, "Grid", "grid", "A1-00001-0000000001-I", grid);
unit_rule!(Iban, "Iban", "iban", "DE36000000000000000000", iban);
unit_rule!(Imei, "Imei", "imei", "000000000000000", |value: &str| {
    value.len() == 15 && luhn(value)
});
unit_rule!(Isin, "Isin", "isin", "US0000000002", |value: &str| luhn(
    &Isin::normalize(value)
));
unit_rule!(Isrc, "Isrc", "isrc", "US-ABC-24-00001", isrc);
unit_rule!(Issn, "Issn", "issn", "2049-3630", issn);
unit_rule!(Luhn, "Luhn", "luhn", "446667651", luhn);
unit_rule!(Ulid, "Ulid", "ulid", "01ARZ3NDEKTSV4RRFFQ69G5FAV", ulid);

length_rule!(
    Ean,
    "Ean",
    "ean",
    "96385074",
    8,
    &[8, 13],
    |value: &str, lengths: &[usize]| {
        lengths.contains(&value.len()) && digits(value.as_bytes()) && ean_checksum(value.as_bytes())
    }
);
length_rule!(Gtin, "Gtin", "gtin", "012345678905", 12, &[8, 12, 13, 14], gtin);
length_rule!(Isbn, "Isbn", "isbn", "0306406152", 10, &[10, 13], isbn);

fn austrian(value: &str) -> bool {
    let mut numbers = [0; 10];
    let mut count = 0;
    for byte in value.bytes().filter(|&b| b != b' ') {
        if count == numbers.len() || !byte.is_ascii_digit() {
            return false;
        }
        numbers[count] = u16::from(byte - b'0');
        count += 1;
    }
    let [first, second, third, check, d1, d2, m1, m2, y1, y2] = numbers;
    if count != 10 || first == 0 || !(1..=31).contains(&(10 * d1 + d2)) || !(1..=20).contains(&(10 * m1 + m2))
    {
        return false;
    }
    let sum: u16 = [first, second, third, d1, d2, m1, m2, y1, y2]
        .into_iter()
        .zip([3, 7, 9, 5, 8, 4, 2, 1, 6])
        .map(|(n, w)| n * w)
        .sum();
    sum % 11 == check
}

fn take_ascii<'a>(input: &mut &'a [u8], len: usize, class: fn(&u8) -> bool) -> Option<&'a [u8]> {
    let (part, rest) = input.split_at_checked(len)?;
    if !part.iter().all(class) {
        return None;
    }
    *input = rest;
    Some(part)
}

fn take_separator(input: &mut &[u8], separator: u8) {
    *input = input.strip_prefix(&[separator]).unwrap_or(input);
}

fn bic(value: &str) -> bool {
    let mut rest = value.as_bytes();
    if take_ascii(&mut rest, 4, u8::is_ascii_alphabetic).is_none() {
        return false;
    }
    take_separator(&mut rest, b' ');
    if take_ascii(&mut rest, 2, u8::is_ascii_alphabetic).is_none() {
        return false;
    }
    take_separator(&mut rest, b' ');
    if take_ascii(&mut rest, 2, u8::is_ascii_alphanumeric).is_none() {
        return false;
    }
    take_separator(&mut rest, b' ');
    rest.is_empty() || rest.len() == 3 && rest.iter().all(u8::is_ascii_alphanumeric)
}

fn luhn(value: &str) -> bool {
    let mut sum = 0;
    for (index, byte) in value.bytes().rev().enumerate() {
        if !byte.is_ascii_digit() {
            return false;
        }
        let mut digit = byte - b'0';
        if index % 2 == 1 {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum = (sum + digit) % 10;
    }
    sum == 0
}

fn decimal(byte: u8) -> usize {
    if byte.is_ascii_digit() {
        usize::from(byte - b'0')
    } else {
        0
    }
}

fn ean_checksum(value: &[u8]) -> bool {
    let Some((&check, body)) = value.split_last() else {
        return false;
    };
    let remainder = body
        .iter()
        .rev()
        .enumerate()
        .fold(decimal(check), |sum, (index, &byte)| {
            let weight = if index % 2 == 0 { 3 } else { 1 };
            (sum + decimal(byte) * weight) % 10
        });
    remainder == 0
}

fn gtin(value: &str, lengths: &[usize]) -> bool {
    if !lengths.contains(&value.len()) || !digits(value.as_bytes()) {
        return false;
    }
    match value.as_bytes() {
        [_, body @ ..] if body.len() == 13 => ean_checksum(body),
        body if matches!(body.len(), 8 | 12 | 13) => ean_checksum(body),
        _ => false,
    }
}

fn isbn(value: &str, lengths: &[usize]) -> bool {
    let mut normalized = [0; 13];
    let mut count = 0;
    for byte in value
        .bytes()
        .filter(|b| b.is_ascii_digit() || matches!(b, b'X' | b'x'))
    {
        if count == normalized.len() {
            return false;
        }
        normalized[count] = byte;
        count += 1;
    }
    if !lengths.contains(&count) {
        return false;
    }
    match &normalized[..count] {
        body if count == 10 => {
            body.iter()
                .zip((1..=10).rev())
                .map(|(&b, weight)| isbn_digit(b) * weight)
                .sum::<usize>()
                % 11
                == 0
        }
        body @ [b'9', b'7', b'8' | b'9', ..] if count == 13 => ean_checksum(body),
        _ => false,
    }
}

fn isbn_digit(byte: u8) -> usize {
    if matches!(byte, b'x' | b'X') {
        10
    } else {
        decimal(byte)
    }
}

impl Isin {
    /// Expand ASCII uppercase letters before the last byte, like PHP `Isin::normalize`.
    ///
    /// ```
    /// use laravel_rust_validation_core::Isin;
    /// assert_eq!(Isin::normalize("US0000000002"), "30280000000002");
    /// ```
    pub fn normalize(value: &str) -> String {
        let mut normalized = String::with_capacity(value.len());
        for (index, ch) in value.char_indices() {
            if ch.is_ascii_uppercase() && index + 1 < value.len() {
                let n = ch as u8 - b'A' + 10;
                normalized.push(char::from(b'0' + n / 10));
                normalized.push(char::from(b'0' + n % 10));
            } else {
                normalized.push(ch);
            }
        }
        normalized
    }
}

fn isrc(value: &str) -> bool {
    let mut bytes = value.bytes().filter(u8::is_ascii_alphanumeric);
    (0..2).all(|_| bytes.next().is_some_and(|b| b.is_ascii_alphabetic()))
        && (0..3).all(|_| bytes.next().is_some())
        && (0..7).all(|_| bytes.next().is_some_and(|b| b.is_ascii_digit()))
        && bytes.next().is_none()
}

fn issn(value: &str) -> bool {
    let [a, b, c, d, b'-', e, f, g, check] = *value.as_bytes() else {
        return false;
    };
    let body = [a, b, c, d, e, f, g];
    if !digits(&body) || !(check.is_ascii_digit() || matches!(check, b'X' | b'x')) {
        return false;
    }
    let sum: usize = body
        .into_iter()
        .zip((2..=8).rev())
        .map(|(b, w)| decimal(b) * w)
        .sum();
    (sum + isbn_digit(check)).is_multiple_of(11)
}

fn alnum_value(byte: u8) -> usize {
    if byte.is_ascii_digit() {
        decimal(byte)
    } else {
        usize::from(byte.to_ascii_uppercase() - b'A') + 10
    }
}

fn grid(value: &str) -> bool {
    let mut body = if value.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("GRID:")) {
        &value.as_bytes()[5..]
    } else {
        value.as_bytes()
    };
    let Some(rest) = body.strip_prefix(b"A1").or_else(|| body.strip_prefix(b"a1")) else {
        return false;
    };
    body = rest;
    take_separator(&mut body, b'-');
    let Some(issuer) = take_ascii(&mut body, 5, u8::is_ascii_alphanumeric) else {
        return false;
    };
    take_separator(&mut body, b'-');
    let Some(release) = take_ascii(&mut body, 10, u8::is_ascii_alphanumeric) else {
        return false;
    };
    take_separator(&mut body, b'-');
    let [check] = body else {
        return false;
    };
    if !check.is_ascii_alphanumeric() {
        return false;
    }
    let product = b"A1"
        .iter()
        .chain(issuer)
        .chain(release)
        .fold(36, |product, &byte| {
            let sum = (product + alnum_value(byte)) % 36;
            (2 * if sum == 0 { 36 } else { sum }) % 37
        });
    37 - product == alnum_value(*check)
}

fn ulid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 26
        && !matches!(bytes[0], b'8' | b'9')
        && bytes
            .iter()
            .all(|b| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&b.to_ascii_uppercase()))
}

fn iban(value: &str) -> bool {
    use laravel_rust_iban_core::{checksum_string_replace, country, mod97_10};

    if value.len() > 1024 {
        return false;
    }
    let mut normalized = String::with_capacity(value.len());
    for byte in value.bytes().filter(|&b| b != b' ') {
        if !byte.is_ascii_alphanumeric() {
            return false;
        }
        normalized.push(char::from(byte.to_ascii_uppercase()));
    }
    let Some((header, body)) = normalized.split_at_checked(4) else {
        return false;
    };
    let code = &header[..2];
    if !header.as_bytes()[2..4].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let length = country(code).map_or_else(
        || partial_iban_length(code),
        |record| usize::from(record.iban_length()),
    );
    if normalized.len() != length {
        return false;
    }
    checksum_string_replace(&format!("{body}{header}")).is_ok_and(|decimal| mod97_10(&decimal))
}

// Experimental lengths in intervention/validation 4.7.0 (MIT), src/Rules/Iban.php.
fn partial_iban_length(code: &str) -> usize {
    match code {
        "AO" | "CV" | "GW" | "MZ" => 25,
        "DZ" | "IR" => 26,
        "CF" | "CG" | "CM" | "GA" | "GQ" | "KM" | "MG" | "TD" => 27,
        "BF" | "BJ" | "CI" | "MA" | "ML" | "NE" | "SN" | "TG" => 28,
        _ => 0,
    }
}

/// PHP `Intervention\Validation\Rules\Vin`.
///
/// ```
/// use laravel_rust_validation_core::{RuleCheck, Vin};
/// assert!(Vin::new().is_valid("11111111111111111"));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Vin {
    check_digit: bool,
}

impl Vin {
    /// Use the default format-only PHP `Vin` check.
    ///
    /// ```
    /// use laravel_rust_validation_core::{RuleCheck, Vin};
    /// assert!(Vin::new().is_valid("11111111011111111"));
    /// ```
    pub const fn new() -> Self {
        Self { check_digit: false }
    }

    /// Set PHP `Vin`'s North American check-digit option.
    ///
    /// ```
    /// use laravel_rust_validation_core::{RuleCheck, Vin};
    /// assert!(Vin::with_check_digit(true).is_valid("11111113X11111111"));
    /// ```
    pub const fn with_check_digit(check_digit: bool) -> Self {
        Self { check_digit }
    }
}

impl RuleCheck for Vin {
    fn is_valid(&self, value: &str) -> bool {
        let bytes = value.as_bytes();
        if bytes.len() != 17 {
            return false;
        }
        let mut sum = 0;
        for (&b, weight) in bytes
            .iter()
            .zip([8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2])
        {
            let code = match b {
                b'0'..=b'9' => b - b'0',
                b'A'..=b'H' => b - b'A' + 1,
                b'J'..=b'N' => b - b'J' + 1,
                b'P' => 7,
                b'R' => 9,
                b'S'..=b'Z' => b - b'S' + 2,
                _ => return false,
            };
            sum += u16::from(code) * weight;
        }
        let remainder = sum % 11;
        !self.check_digit
            || if remainder == 10 {
                bytes[8] == b'X'
            } else {
                decimal(bytes[8]) == usize::from(remainder) && bytes[8].is_ascii_digit()
            }
    }

    fn shortname(&self) -> &'static str {
        "vin"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iban_checks_raw_size_and_ascii_before_normalizing() {
        let padded = format!("{}DE36000000000000000000", " ".repeat(1002));
        assert!(Iban.is_valid(&padded));
        assert!(!Iban.is_valid(&format!("{padded} ")));
        assert!(!Iban.is_valid("DE36\t000000000000000000"));
        assert!(!Iban.is_valid("ＤＥ36000000000000000000"));
        assert!(!Iban.is_valid("DEAA000000000000000072"));
        assert!(!Issn.is_valid("0378-5955\n"));
        assert!(!Bic.is_valid("TESTBEBB\n"));
        assert!(!Ulid.is_valid("01ARZ3NDEKTSV4RRFFQ69G5FAV\n"));
        assert!(!Vin::new().is_valid("11111111011111111\n"));
    }
}
