use unicode_general_category::{GeneralCategory, get_general_category};

use super::{RuleCheck, before_final_lf};

unit_rule!(CamelCase, "Camelcase", "camelcase", "fooBar", camel_case);
unit_rule!(KebabCase, "Kebabcase", "kebabcase", "foo-bar", |value| {
    lower_words(value, '-')
});
unit_rule!(Lowercase, "Lowercase", "lowercase", "déjà vu", |value: &str| {
    value.chars().all(|ch| ch.to_lowercase().eq([ch]))
});
unit_rule!(Slug, "Slug", "slug", "Foo-123", |value| ascii_words(
    value,
    &['-']
));
unit_rule!(SnakeCase, "Snakecase", "snakecase", "foo_bar", |value| {
    lower_words(value, '_')
});
unit_rule!(TitleCase, "Titlecase", "titlecase", "Title 2", |value: &str| {
    value.split(' ').all(|word| {
        word.chars()
            .next()
            .is_some_and(|ch| uppercase_letter(ch) || ch.is_ascii_digit())
    })
});
unit_rule!(Uppercase, "Uppercase", "uppercase", "DÉJÀ VU", |value: &str| {
    value.chars().all(|ch| ch.to_uppercase().eq([ch]))
});
unit_rule!(Username, "Username", "username", "a-b_1", |value: &str| {
    value.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && ascii_words(value, &['-', '_'])
});

fn lowercase_letter(ch: char) -> bool {
    get_general_category(ch) == GeneralCategory::LowercaseLetter
}

fn uppercase_letter(ch: char) -> bool {
    get_general_category(ch) == GeneralCategory::UppercaseLetter
}

fn camel_case(value: &str) -> bool {
    let mut needs_lower = true;
    for (index, ch) in before_final_lf(value).chars().enumerate() {
        if lowercase_letter(ch) {
            needs_lower = false;
        } else if uppercase_letter(ch) && (!needs_lower || index == 0) {
            needs_lower = true;
        } else {
            return false;
        }
    }
    !needs_lower
}

fn lower_words(value: &str, delimiter: char) -> bool {
    before_final_lf(value)
        .split(delimiter)
        .all(|word| !word.is_empty() && word.chars().all(lowercase_letter))
}

fn ascii_words(value: &str, delimiters: &[char]) -> bool {
    before_final_lf(value)
        .split(delimiters)
        .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric()))
}
