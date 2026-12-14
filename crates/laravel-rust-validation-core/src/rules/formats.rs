use std::net::IpAddr;

use super::{RuleCheck, ascii_word, digits};

unit_rule!(Base64, "Base64", "base64", "Zg==", canonical_base64);
unit_rule!(Cidr, "Cidr", "cidr", "192.0.2.0/24", cidr);
unit_rule!(DomainName, "Domainname", "domainname", "hüte.example", domain);
unit_rule!(Jwt, "Jwt", "jwt", "abc.def.ghi", jwt);
unit_rule!(MimeType, "MimeType", "mimetype", "text/plain", mime_type);
unit_rule!(Semver, "Semver", "semver", "1.0.0-rc.1+build", semver);

fn canonical_base64(value: &str) -> bool {
    if !value.len().is_multiple_of(4) {
        return false;
    }
    let body = value.trim_end_matches('=');
    let padding = value.len() - body.len();
    if padding > 2
        || !body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))
    {
        return false;
    }
    if padding == 0 {
        return true;
    }
    // Padding clears unused bits in the last sextet in PHP's encode/decode round trip.
    let alphabet = base64::alphabet::STANDARD.as_str().as_bytes();
    body.as_bytes().last().is_some_and(|last| {
        alphabet.iter().position(|b| b == last).is_some_and(|index| {
            let unused_bits = if padding == 1 { 2 } else { 4 };
            index.is_multiple_of(1 << unused_bits)
        })
    })
}

fn cidr(value: &str) -> bool {
    let Some((ip, mask)) = value.split_once('/') else {
        return false;
    };
    let mask = mask.trim_matches([' ', '\t', '\n', '\r', '\x0b']);
    unsigned_integer(mask) && mask.parse::<u8>().is_ok_and(|n| n <= 32) && ip.parse::<IpAddr>().is_ok()
}

fn unsigned_integer(value: &str) -> bool {
    digits(value.as_bytes()) && (value.len() == 1 || !value.starts_with('0'))
}

fn domain(value: &str) -> bool {
    use idna::{
        AsciiDenyList,
        uts46::{DnsLength, Hyphens, Uts46},
    };

    if value.is_empty() || value.len() > 4096 || value.bytes().any(|b| b.is_ascii_control()) {
        return false;
    }
    let uts46 = Uts46::new();
    let Ok(ascii) = uts46.to_ascii(
        value.as_bytes(),
        AsciiDenyList::EMPTY,
        Hyphens::Check,
        DnsLength::Verify,
    ) else {
        return false;
    };
    let Some((_, tld)) = ascii.rsplit_once('.') else {
        return false;
    };
    let labels_ok = ascii.split('.').all(|label| {
        if !label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return false;
        }
        if label.starts_with("xn--") {
            let (decoded, res) = uts46.to_unicode(label.as_bytes(), AsciiDenyList::EMPTY, Hyphens::Check);
            return res.is_ok() && !decoded.chars().any(|ch| ch.is_control());
        }
        true
    });
    labels_ok && (tld.starts_with("xn--") || tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()))
}

fn jwt(value: &str) -> bool {
    let mut parts = value.split('.');
    (0..3).all(|_| {
        parts
            .next()
            .is_some_and(|part| !part.is_empty() && part.bytes().all(|b| ascii_word(b) || b == b'-'))
    }) && parts.next().is_none()
}

fn mime_type(value: &str) -> bool {
    let Some((kind, subtype)) = value.split_once('/') else {
        return false;
    };
    const KINDS: [&str; 10] = [
        "multipart",
        "application",
        "audio",
        "image",
        "message",
        "text",
        "video",
        "font",
        "example",
        "model",
    ];
    KINDS.iter().any(|kind_name| kind.eq_ignore_ascii_case(kind_name))
        && !subtype.is_empty()
        && subtype
            .bytes()
            .all(|b| ascii_word(b) || matches!(b, b'-' | b'+' | b'.'))
}

fn semver(value: &str) -> bool {
    let (version, build) = value.split_once('+').map_or((value, None), |(v, b)| (v, Some(b)));
    let (core, prerelease) = version
        .split_once('-')
        .map_or((version, None), |(v, p)| (v, Some(p)));
    let identifier =
        |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let mut parts = core.split('.');
    (0..3).all(|_| parts.next().is_some_and(unsigned_integer))
        && parts.next().is_none()
        && prerelease.is_none_or(|p| {
            p.split('.')
                .all(|part| identifier(part) && (!digits(part.as_bytes()) || unsigned_integer(part)))
        })
        && build.is_none_or(|b| b.split('.').all(identifier))
}

/// PHP `Intervention\Validation\Rules\DataUri`. Validates the declared media type and syntax.
///
/// ```
/// use laravel_rust_validation_core::{DataUri, RuleCheck};
/// assert!(DataUri::new().is_valid("data:text/plain,example"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct DataUri {
    media_types: Option<Vec<String>>,
}

impl DataUri {
    /// Allow any PHP `DataUri` media type, including an omitted one.
    ///
    /// ```
    /// use laravel_rust_validation_core::{DataUri, RuleCheck};
    /// assert!(DataUri::new().is_valid("data:,example"));
    /// ```
    pub const fn new() -> Self {
        Self { media_types: None }
    }

    /// Set PHP `DataUri`'s exact media-type allowlist. An empty list rejects every value.
    ///
    /// ```
    /// use laravel_rust_validation_core::{DataUri, RuleCheck};
    /// let rule = DataUri::with_media_types(Some(vec!["text/plain".into()]));
    /// assert!(rule.is_valid("data:text/plain,example"));
    /// assert!(!rule.is_valid("data:,example"));
    /// ```
    pub const fn with_media_types(media_types: Option<Vec<String>>) -> Self {
        Self { media_types }
    }
}

impl RuleCheck for DataUri {
    fn is_valid(&self, value: &str) -> bool {
        let Some((header, data)) = value.strip_prefix("data:").and_then(|v| v.split_once(',')) else {
            return false;
        };
        let (header, encoded) = header
            .strip_suffix(";base64")
            .map_or((header, false), |h| (h, true));
        let mut parts = header.split(';');
        let Some(media) = parts.next() else {
            return false;
        };
        if !media.is_empty() && !mime_type(media) {
            return false;
        }
        if self
            .media_types
            .as_ref()
            .is_some_and(|types| !types.iter().any(|t| !media.is_empty() && t == media))
        {
            return false;
        }
        let parameter_token =
            |token: &str| !token.is_empty() && token.bytes().all(|b| ascii_word(b) || b == b'-');
        if !parts.all(|part| {
            part.split_once('=')
                .is_some_and(|(key, value)| parameter_token(key) && parameter_token(value))
        }) {
            return false;
        }
        // Validate the complete Base64 payload so embedded or trailing newlines cannot smuggle unvalidated bytes.
        !encoded || !data.is_empty() && canonical_base64(data)
    }

    fn shortname(&self) -> &'static str {
        "datauri"
    }
}

/// PHP `Intervention\Validation\Rules\Htmlclean`, comparing input with PHP `strip_tags` behavior.
///
/// ```
/// use laravel_rust_validation_core::HtmlClean;
/// assert!(HtmlClean.is_valid("one < two"));
/// assert!(!HtmlClean.is_valid("<strong>text</strong>"));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct HtmlClean;

impl HtmlClean {
    /// Check whether PHP `Htmlclean::isValid` would preserve the entire text.
    ///
    /// A successful check is insufficient to render the string as trusted HTML.
    ///
    /// ```
    /// use laravel_rust_validation_core::HtmlClean;
    /// assert!(HtmlClean.is_valid("two > one"));
    /// assert!(!HtmlClean.is_valid("><"));
    /// ```
    pub fn is_valid(&self, value: &str) -> bool {
        let mut bytes = value.bytes().peekable();
        while let Some(byte) = bytes.next() {
            // Once strip_tags would drop any byte, equality is impossible.
            if byte == 0
                || byte == b'<'
                    && !bytes
                        .peek()
                        .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c))
            {
                return false;
            }
        }
        true
    }

    /// Check optional text, matching PHP `Htmlclean::isValid(null)`.
    ///
    /// ```
    /// use laravel_rust_validation_core::HtmlClean;
    /// assert!(HtmlClean.is_valid_opt(None));
    /// ```
    pub fn is_valid_opt(&self, value: Option<&str>) -> bool {
        value.is_none_or(|text| self.is_valid(text))
    }
}

impl RuleCheck for HtmlClean {
    fn is_valid(&self, value: &str) -> bool {
        self.is_valid(value)
    }

    fn shortname(&self) -> &'static str {
        "htmlclean"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_uts46_examples() {
        for value in ["we❤️it.example", "💩.example", "fußball.example"] {
            assert!(DomainName.is_valid(value), "rejected {value}");
        }
        assert!(!DomainName.is_valid("xn--ao3ao12-39.example"));
        assert!(!DomainName.is_valid("ab--cd.example"));
        assert!(!DomainName.is_valid("a\u{200d}b.example"));
        assert!(!DomainName.is_valid(""));
        assert!(!DomainName.is_valid("example.com\0"));
        assert!(!DomainName.is_valid("xn--a\0.example"));
        assert!(!DomainName.is_valid("xn--a-0ea.example"));
        assert!(!DomainName.is_valid("xn--.example"));
        assert!(!DomainName.is_valid(&"\u{ad}".repeat(2049)));
    }

    #[test]
    fn strip_tags_equality_edges() {
        for value in [
            "<",
            "><",
            "<>",
            "<0>",
            "<html>",
            "</p>",
            "<!-- comment -->",
            "<?php ?>",
            "<br/>",
            "a\0b",
        ] {
            assert!(!HtmlClean.is_valid(value), "accepted {value:?}");
        }
        assert!(HtmlClean.is_valid("one < two"));
        assert!(HtmlClean.is_valid("<\ttext>"));
    }

    #[test]
    fn data_uri_base64_and_allowlist_edges() {
        assert!(Base64.is_valid(""));
        assert!(!Base64.is_valid("Zh=="));
        assert!(!DataUri::new().is_valid("data:;base64,"));
        assert!(DataUri::new().is_valid("data:;base64,Zm9v"));
        assert!(!DataUri::with_media_types(Some(vec![])).is_valid("data:text/plain,x"));
        assert!(!DataUri::new().is_valid("data:;base64,Zm9v\nmore"));
        assert!(!DataUri::new().is_valid("data:;base64,Zm9v\n"));
        assert!(!Jwt.is_valid("abc.def.ghi\n"));
        assert!(!Semver.is_valid("1.0.0\n"));
        assert!(!MimeType.is_valid("text/plain\n"));
    }

    #[test]
    fn cidr_rejects_noncanonical_mask_syntax() {
        for mask in ["08", "+8", "-0", "8.0", "8/8", "33", "\u{0}8"] {
            assert!(!Cidr.is_valid(&format!("192.0.2.0/{mask}")), "accepted {mask}");
        }
    }
}
