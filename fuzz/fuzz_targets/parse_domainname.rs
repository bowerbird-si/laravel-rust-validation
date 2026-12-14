#![no_main]

use laravel_rust_validation_core::{DomainName, RuleCheck};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(value) = std::str::from_utf8(bytes) {
        let _ = DomainName.is_valid(value);
    }
});
