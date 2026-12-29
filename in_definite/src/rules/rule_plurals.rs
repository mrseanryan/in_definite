use super::rule_acronyms;

// Assume the noun ends the phrase or precedes "of", as in "a pair of shoes".
pub fn is_plural(phrase: &str) -> bool {
    let noun = phrase
        .split_whitespace()
        .take_while(|word| !word.eq_ignore_ascii_case("of"))
        .last()
        .unwrap_or("")
        .trim_end_matches(|c| ".,!?;:'’".contains(c));

    // Keep the library's treatment of all-uppercase words as acronyms (GPS),
    // but allow a lowercase plural suffix on an acronym (CPUs).
    if rule_acronyms::is_acronym(noun) {
        return false;
    }
    if noun.len() > 2 && noun.ends_with('s') && rule_acronyms::is_acronym(&noun[..noun.len() - 1]) {
        return true;
    }

    let word = noun.to_ascii_lowercase();
    let word = word.as_str();
    if PLURAL_EXCEPTIONS.contains(&word) {
        return true;
    }

    word.len() > 2
        && word.ends_with('s')
        && !SINGULAR_ENDINGS.iter().any(|ending| word.ends_with(ending))
        && !SINGULAR_EXCEPTIONS.contains(&word)
}

const SINGULAR_ENDINGS: &[&str] = &["ss", "us", "is", "'s", "’s"];

const SINGULAR_EXCEPTIONS: &[&str] = &[
    "alias", "atlas", "bias", "canvas", "chaos", "cosmos", "eugenics", "gas", "lens", "means",
    "news", "physics", "series", "species", "upas",
];

const PLURAL_EXCEPTIONS: &[&str] = &[
    "alumni",
    "children",
    "criteria",
    "emus",
    "feet",
    "geese",
    "lice",
    "men",
    "menus",
    "mice",
    "oxen",
    "people",
    "phenomena",
    "skis",
    "taxis",
    "teeth",
    "women",
];
