//! CLDR-lite plural category selection.

use serde::{Deserialize, Serialize};

/// CLDR plural categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PluralForm {
    /// `zero` form.
    Zero,
    /// `one` form.
    One,
    /// `two` form.
    Two,
    /// `few` form.
    Few,
    /// `many` form.
    Many,
    /// `other` form (always present).
    Other,
}

impl PluralForm {
    /// Index into a `msgstr[n]` array, matching gettext convention
    /// where the array is ordered zero,one,two,few,many,other and
    /// missing forms fall back to `other`.
    pub fn gettext_index(self) -> usize {
        match self {
            PluralForm::Zero => 0,
            PluralForm::One => 1,
            PluralForm::Two => 2,
            PluralForm::Few => 3,
            PluralForm::Many => 4,
            PluralForm::Other => 5,
        }
    }

    /// Category name.
    pub fn as_str(&self) -> &'static str {
        match self {
            PluralForm::Zero => "zero",
            PluralForm::One => "one",
            PluralForm::Two => "two",
            PluralForm::Few => "few",
            PluralForm::Many => "many",
            PluralForm::Other => "other",
        }
    }
}

/// Select the plural form for `n` under `lang` (ISO 639 code, lowercase).
///
/// Implements the common CLDR cardinal rules; languages not listed use
/// the English-style `one`/`other` split.
pub fn plural_form(lang: &str, n: i64) -> PluralForm {
    let n = n.unsigned_abs();
    let lang = lang.to_lowercase();
    match lang.as_str() {
        // no plural distinction
        "ja" | "zh" | "ko" | "vi" | "th" | "id" | "ms" | "tr" | "fa" | "bo" | "my" => {
            PluralForm::Other
        }
        // one/other (English-style)
        "en" | "de" | "nl" | "sv" | "da" | "no" | "fi" | "el" | "it" | "es" | "pt" | "fr"
        | "hu" | "eu" | "ca" | "gl" | "is" | "lb" | "af" | "sq" | "sw" | "ur" => {
            // French: 0 and 1 are singular
            if lang == "fr" {
                if n <= 1 {
                    PluralForm::One
                } else {
                    PluralForm::Other
                }
            } else if n == 1 {
                PluralForm::One
            } else {
                PluralForm::Other
            }
        }
        // zero/one/other (Arabic family simplified)
        "ar" => {
            if n == 0 {
                PluralForm::Zero
            } else if n == 1 {
                PluralForm::One
            } else if n == 2 {
                PluralForm::Two
            } else if n <= 10 {
                PluralForm::Few
            } else if n <= 99 {
                PluralForm::Many
            } else {
                PluralForm::Other
            }
        }
        // one/few/many/other (Russian/Ukrainian/Belarusian)
        "ru" | "uk" | "be" | "hr" | "sr" | "bs" => {
            let mod10 = n % 10;
            let mod100 = n % 100;
            if mod10 == 1 && mod100 != 11 {
                PluralForm::One
            } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
                PluralForm::Few
            } else if mod10 == 0 || (5..=9).contains(&mod10) || (11..=14).contains(&mod100) {
                PluralForm::Many
            } else {
                PluralForm::Other
            }
        }
        // one/few/other (Polish, Czech simplified)
        "pl" | "cs" | "sk" => {
            let mod10 = n % 10;
            let mod100 = n % 100;
            if n == 1 {
                PluralForm::One
            } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
                PluralForm::Few
            } else {
                PluralForm::Many
            }
        }
        // Hebrew: one/two/many/other simplified
        "he" | "iw" => {
            if n == 1 {
                PluralForm::One
            } else if n == 2 {
                PluralForm::Two
            } else {
                PluralForm::Many
            }
        }
        _ => {
            if n == 1 {
                PluralForm::One
            } else {
                PluralForm::Other
            }
        }
    }
}

/// Map a CLDR form to a gettext `msgstr[n]` slot index for languages whose
/// plural arrays follow the standard 6-slot order. For 2-form languages
/// gettext arrays are `[one, other]` at slots 1 and 5; we expose a helper
/// that returns the conventional gettext index for a given language.
pub fn gettext_slot(lang: &str, form: PluralForm) -> usize {
    // Languages with 2 plural forms store [singular, plural] i.e. slots
    // for `one` and `other` are 0 and 1 in the .po msgstr[n] list.
    let two_form = matches!(
        lang,
        "en" | "de"
            | "nl"
            | "sv"
            | "da"
            | "no"
            | "fi"
            | "el"
            | "it"
            | "es"
            | "pt"
            | "fr"
            | "hu"
            | "eu"
            | "ca"
            | "gl"
            | "is"
            | "lb"
            | "af"
            | "sq"
            | "sw"
    );
    if two_form {
        return match form {
            PluralForm::One => 0,
            _ => 1,
        };
    }
    // Single-form languages have one msgstr (no index) — caller handles.
    if matches!(
        lang,
        "ja" | "zh" | "ko" | "vi" | "th" | "id" | "ms" | "tr" | "fa" | "bo" | "my"
    ) {
        return 0;
    }
    form.gettext_index()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_rules() {
        assert_eq!(plural_form("en", 1), PluralForm::One);
        assert_eq!(plural_form("en", 0), PluralForm::Other);
        assert_eq!(plural_form("en", 5), PluralForm::Other);
        assert_eq!(plural_form("fr", 0), PluralForm::One);
        assert_eq!(plural_form("fr", 2), PluralForm::Other);
    }

    #[test]
    fn no_plural_languages() {
        assert_eq!(plural_form("ja", 5), PluralForm::Other);
        assert_eq!(plural_form("zh", 100), PluralForm::Other);
    }

    #[test]
    fn arabic_rules() {
        assert_eq!(plural_form("ar", 0), PluralForm::Zero);
        assert_eq!(plural_form("ar", 1), PluralForm::One);
        assert_eq!(plural_form("ar", 2), PluralForm::Two);
        assert_eq!(plural_form("ar", 5), PluralForm::Few);
        assert_eq!(plural_form("ar", 50), PluralForm::Many);
        assert_eq!(plural_form("ar", 100), PluralForm::Other);
    }

    #[test]
    fn slavic_rules() {
        assert_eq!(plural_form("ru", 1), PluralForm::One);
        assert_eq!(plural_form("ru", 11), PluralForm::Many);
        assert_eq!(plural_form("ru", 21), PluralForm::One);
        assert_eq!(plural_form("ru", 3), PluralForm::Few);
        assert_eq!(plural_form("ru", 5), PluralForm::Many);
        assert_eq!(plural_form("ru", 22), PluralForm::Few);
    }

    #[test]
    fn gettext_slots() {
        assert_eq!(gettext_slot("en", PluralForm::One), 0);
        assert_eq!(gettext_slot("en", PluralForm::Other), 1);
        assert_eq!(gettext_slot("ja", PluralForm::Other), 0);
        assert_eq!(gettext_slot("ru", PluralForm::Few), 3);
    }
}
