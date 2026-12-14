#![no_main]

use laravel_rust_validation_core::{DataUri, RuleCheck};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(value) = std::str::from_utf8(bytes) {
        let _ = DataUri::new().is_valid(value);
        let _ = DataUri::with_media_types(Some(vec!["text/plain".into()])).is_valid(value);
    }
});
