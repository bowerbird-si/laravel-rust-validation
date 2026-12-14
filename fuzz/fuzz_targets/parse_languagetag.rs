#![no_main]

use laravel_rust_validation_core::{LanguageTag, RuleCheck};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(value) = std::str::from_utf8(bytes) {
        let _ = LanguageTag::new().is_valid(value);
        let _ = LanguageTag::new()
            .allow_script(true)
            .allow_variants(true)
            .allow_extensions(true)
            .allow_private_use(true)
            .strict(false)
            .is_valid(value);
        let _ = LanguageTag::new().delimiter("_").is_valid(value);
    }
});
