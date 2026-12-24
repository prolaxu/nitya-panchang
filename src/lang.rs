//! The languages. Each is a file in `lang/` with lines of `key = words`;
//! `|` parts a list, and `{}` is where a number, time or name goes.

use std::collections::HashMap;

/// How the lunar months of its readers usually end, if they agree on it.
type Amanta = Option<bool>;

macro_rules! languages {
    ($($code:literal $amanta:expr,)*) => {
        const ALL: &[(&str, &str, Amanta)] =
            &[$(($code, include_str!(concat!("../lang/", $code, ".txt")), $amanta)),*];
    };
}

languages! {
    "en" None,
    "hi" Some(false),
    "sa" None,
    "mr" Some(true),
    "gu" Some(true),
    "bn" None,
    "as" None,
    "or" Some(false),
    "pa" Some(false),
    "ta" Some(true),
    "te" Some(true),
    "kn" Some(true),
    "ml" Some(true),
    "ne" Some(false),
}

#[derive(PartialEq, Eq, Debug)]
pub struct Lang {
    pub code: &'static str,
    pub amanta: Amanta,
    lines: HashMap<&'static str, &'static str>,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::new("en")
    }
}

impl Lang {
    /// English for a code that isn't in the list.
    pub fn new(code: &str) -> Lang {
        let (code, text, amanta) = *ALL.iter().find(|l| l.0 == code).unwrap_or(&ALL[0]);
        let line = |l: &'static str| l.split_once('=').map(|(k, v)| (k.trim(), v.trim()));
        Lang {
            code,
            amanta,
            lines: text.lines().filter_map(line).collect(),
        }
    }

    pub fn word(&self, key: &str) -> &'static str {
        self.lines.get(key).copied().unwrap_or_default()
    }

    /// One of a list.
    pub fn name(&self, key: &str, index: usize) -> &'static str {
        self.word(key).split('|').nth(index).unwrap_or_default().trim()
    }

    /// The words with these in the places of `{}`.
    pub fn fill(&self, key: &str, with: &[&str]) -> String {
        let mut with = with.iter();
        let mut parts = self.word(key).split("{}");
        let mut text = parts.next().unwrap_or_default().to_string();
        for part in parts {
            text += with.next().copied().unwrap_or_default();
            text += part;
        }
        text
    }

    /// The zero of its own digits; the others follow it.
    fn zero(&self) -> Option<char> {
        Some(match self.code {
            "hi" | "sa" | "mr" | "ne" => '०',
            "bn" | "as" => '০',
            "pa" => '੦',
            "gu" => '૦',
            "or" => '୦',
            "ta" => '௦',
            "te" => '౦',
            "kn" => '೦',
            "ml" => '൦',
            _ => return None,
        })
    }

    pub fn has_digits(&self) -> bool {
        self.zero().is_some()
    }

    /// Whether to use them unless told otherwise. Few who read Tamil and
    /// Malayalam today can read theirs.
    pub fn own_digits(&self) -> bool {
        self.has_digits() && !matches!(self.code, "ta" | "ml")
    }

    /// `text` with its own digits for 0 to 9.
    pub fn digits(&self, text: &str) -> String {
        let Some(zero) = self.zero() else {
            return text.into();
        };
        let own = |c: char| match c.to_digit(10) {
            Some(n) => char::from_u32(zero as u32 + n).unwrap_or(c),
            None => c,
        };
        text.chars().map(own).collect()
    }

    pub fn keys(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.lines.iter().map(|(k, v)| (*k, *v))
    }
}

/// `text` with 0 to 9 for the digits of any of the scripts, to read what was
/// typed.
pub fn plain(text: &str) -> String {
    const ZEROS: [char; 9] = ['०', '০', '੦', '૦', '୦', '௦', '౦', '೦', '൦'];
    let digit = |c: char| ZEROS.iter().find_map(|z| char::from_digit((c as u32).checked_sub(*z as u32)?, 10));
    text.chars().map(|c| digit(c).unwrap_or(c)).collect()
}

/// The code of every language, English first.
pub fn codes() -> impl Iterator<Item = &'static str> {
    ALL.iter().map(|l| l.0)
}

pub fn known(code: &str) -> Option<&'static str> {
    codes().find(|c| *c == code)
}

/// The computer's language, if it is one of ours.
pub fn of_system() -> &'static str {
    let set = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(set).unwrap_or_default();
    known(locale.split(['_', '.', '-']).next().unwrap_or_default()).unwrap_or("en")
}
