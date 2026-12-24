//! Every language says everything English does.

use nitya_panchang::lang::{Lang, codes, known, plain};

#[test]
fn no_language_misses_a_word() {
    let en = Lang::new("en");
    let mut bad = Vec::new();
    for code in codes() {
        let lang = Lang::new(code);
        assert_eq!(lang.keys().count(), en.keys().count(), "{code}");
        for (key, words) in en.keys() {
            let ours = lang.word(key);
            let same = |what: &str| ours.matches(what).count() == words.matches(what).count();
            if !same("|") || !same("{}") || ours.split('|').any(|w| w.trim().is_empty()) {
                bad.push(format!("{code}: {key} = {ours}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert_eq!(codes().count(), 14);
}

#[test]
fn fills_in_numbers_and_ignores_unknown_languages() {
    assert_eq!(Lang::new("en").fill("hours", &["2", "5"]), "2 h 5 min");
    assert_eq!(Lang::new("ta").fill("left", &["5"]), "இன்னும் 5");
    assert_eq!(Lang::new("xx").code, "en");
    assert_eq!(known("fr"), None);
}

#[test]
fn digits_go_there_and_back() {
    assert_eq!(Lang::new("hi").digits("7:11 AM, 2083"), "७:११ AM, २०८३");
    assert_eq!(Lang::new("en").digits("2083"), "2083");
    for code in codes() {
        let own = Lang::new(code).digits("0123456789");
        assert_eq!(own != "0123456789", Lang::new(code).has_digits(), "{code}");
        assert!(own.chars().all(|c| c.is_numeric()), "{code}: {own}");
        assert_eq!(plain(&own), "0123456789", "{code}");
    }
    assert_eq!(plain("२७.७° N"), "27.7° N");
}
