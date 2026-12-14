use super::{RuleCheck, before_final_lf, digits};

length_rule!(
    HexadecimalColor,
    "Hexadecimalcolor",
    "hexadecimalcolor",
    "#abc",
    3,
    &[3, 4, 6, 8],
    hexadecimal
);
unit_rule!(HslColor, "Hslcolor", "hslcolor", "hsl(180, 10%, 80%)", |value| {
    color(value, &["hsl"])
});
unit_rule!(HsvColor, "Hsvcolor", "hsvcolor", "hsb(180, 10%, 80%)", |value| {
    color(value, &["hsv", "hsb"])
});
unit_rule!(Latitude, "Latitude", "latitude", "90.0", |value| coordinate(
    before_final_lf(value),
    90
));
unit_rule!(Longitude, "Longitude", "longitude", "-180.0", |value| coordinate(
    before_final_lf(value),
    180
));
unit_rule!(LatLng, "LatLng", "latlng", "50.8503, 4.3517", lat_lng);

fn hexadecimal(value: &str, lengths: &[usize]) -> bool {
    let length = value.trim_matches('#').len();
    let value = before_final_lf(value);
    let hex = value.strip_prefix('#').unwrap_or(value);
    lengths.contains(&length)
        && matches!(hex.len(), 3 | 4 | 6 | 8)
        && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn color(value: &str, prefixes: &[&str]) -> bool {
    let Some((name, body)) = before_final_lf(value)
        .strip_suffix(')')
        .and_then(|v| v.split_once('('))
    else {
        return false;
    };
    if !prefixes.iter().any(|p| name.eq_ignore_ascii_case(p)) {
        return false;
    }
    let mut parts = body.split(',');
    let (Some(hue), Some(second), Some(third), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let percent = |value: &str, optional| {
        let value = value.strip_prefix(' ').unwrap_or(value);
        (optional && value.is_empty()) || color_component(value.strip_suffix('%').unwrap_or(value), 100)
    };
    color_component(hue, 360) && percent(second, false) && percent(third, true)
}

fn color_component(value: &str, limit: u16) -> bool {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return false;
    }
    // PHP accepts periods in these fields and compares intval, which stops at the fractional part.
    let integer = value.split_once('.').map_or(value, |(int, _)| int);
    let nonzero = integer.trim_start_matches('0');
    nonzero.is_empty() || nonzero.parse::<u16>().is_ok_and(|n| n <= limit)
}

fn coordinate(value: &str, max: u16) -> bool {
    let unsigned = value.strip_prefix(['+', '-']).unwrap_or(value);
    let (integer, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, None), |(i, f)| (i, Some(f)));
    if integer.len() > 3
        || !digits(integer.as_bytes())
        || max == 90 && integer.len() > 1 && integer.starts_with('0')
        || max == 180 && integer.len() == 3 && !integer.starts_with('1')
        || fraction.is_some_and(|f| !digits(f.as_bytes()))
    {
        return false;
    }
    integer
        .parse::<u16>()
        .is_ok_and(|n| n < max || n == max && fraction.is_none_or(|f| f.bytes().all(|b| b == b'0')))
}

fn lat_lng(value: &str) -> bool {
    before_final_lf(value).split_once(',').is_some_and(|(lat, lng)| {
        coordinate(lat, 90) && coordinate(lng.strip_prefix(' ').unwrap_or(lng), 180)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longitude_does_not_accept_stray_closing_parenthesis() {
        assert!(!Longitude.is_valid("180)"));
        assert!(!LatLng.is_valid("90,180)"));
    }
}
